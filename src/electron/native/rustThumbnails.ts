import path from "path"
import { loadRustAddon } from "./rustEngine"

export const RUST_IMAGE_EXTENSIONS = new Set(["jpg", "jpeg", "jfif", "png", "webp", "bmp", "gif", "tif", "tiff", "ico"])

export function isRustThumbnailSupported(filePath: string): boolean {
    if (typeof filePath !== "string" || !filePath) return false
    const ext = path.extname(filePath).replace(".", "").toLowerCase()
    return RUST_IMAGE_EXTENSIONS.has(ext)
}

export async function generateImageThumbnailNative(inputPath: string, outputPath: string, maxWidth: number): Promise<boolean> {
    if (!isRustThumbnailSupported(inputPath)) return false

    const addon = loadRustAddon()
    if (!addon) return false

    try {
        const clampedWidth = Math.max(16, Math.min(Math.round(maxWidth || 500), 4096))
        return await addon.generateImageThumbnail(inputPath, outputPath, clampedWidth)
    } catch (err) {
        console.warn("Rust thumbnail generation fallback triggered:", inputPath, err)
        return false
    }
}

export async function generateRemoteJpegNative(inputPath: string, maxWidth = 640, quality = 78): Promise<Buffer | null> {
    if (!isRustThumbnailSupported(inputPath)) return null

    const addon = loadRustAddon()
    if (!addon) return null

    try {
        const clampedWidth = Math.max(64, Math.min(Math.round(maxWidth || 640), 1280))
        const clampedQuality = Math.max(30, Math.min(Math.round(quality || 78), 95))
        return await addon.generateRemoteJpegBuffer(inputPath, clampedWidth, clampedQuality)
    } catch (err) {
        console.warn("Rust remote JPEG compression fallback triggered:", inputPath, err)
        return null
    }
}
