import fs from "fs"
import path from "path"

interface RustNativeModule {
    generateImageThumbnail: (inputPath: string, outputPath: string, maxWidth: number) => Promise<boolean>
    generateRemoteJpegBuffer: (inputPath: string, maxWidth: number, quality?: number) => Promise<Buffer>
}

export const RUST_IMAGE_EXTENSIONS = new Set(["jpg", "jpeg", "jfif", "png", "webp", "bmp", "gif", "tif", "tiff", "ico"])

let nativeAddon: RustNativeModule | null | undefined

function getCandidatePaths(): string[] {
    const candidates: string[] = []

    if (process.versions?.electron) {
        try {
            // eslint-disable-next-line @typescript-eslint/no-var-requires
            const { app } = require("electron")
            if (app?.getAppPath) {
                const appPath: string = app.getAppPath()
                const unpacked = path.join(appPath, "public", "assets", "bin", "freeshow_rust.node").replace(`app.asar${path.sep}`, `app.asar.unpacked${path.sep}`)
                candidates.push(unpacked)
            }
        } catch {
            // Running outside Electron main context
        }
    }

    candidates.push(path.resolve(__dirname, "../../../public/assets/bin/freeshow_rust.node"))
    candidates.push(path.join(process.cwd(), "public", "assets", "bin", "freeshow_rust.node"))

    return candidates
}

function loadNativeAddon(): RustNativeModule | null {
    if (nativeAddon !== undefined) return nativeAddon

    for (const candidate of getCandidatePaths()) {
        try {
            if (!fs.existsSync(candidate)) continue
            // eslint-disable-next-line @typescript-eslint/no-var-requires
            const loaded = require(candidate) as RustNativeModule
            if (typeof loaded?.generateImageThumbnail === "function" && typeof loaded?.generateRemoteJpegBuffer === "function") {
                nativeAddon = loaded
                return nativeAddon
            }
        } catch (err) {
            console.warn("Failed to load freeshow_rust.node from", candidate, err)
        }
    }

    nativeAddon = null
    return null
}

export function isRustThumbnailSupported(filePath: string): boolean {
    if (typeof filePath !== "string" || !filePath) return false
    const ext = path.extname(filePath).replace(".", "").toLowerCase()
    return RUST_IMAGE_EXTENSIONS.has(ext)
}

export async function generateImageThumbnailNative(inputPath: string, outputPath: string, maxWidth: number): Promise<boolean> {
    if (!isRustThumbnailSupported(inputPath)) return false

    const addon = loadNativeAddon()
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

    const addon = loadNativeAddon()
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
