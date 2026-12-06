import fs from "fs"
import os from "os"
import path from "path"
import { describe, expect, it } from "vitest"
import { generateImageThumbnailNative, generateRemoteJpegNative, isRustThumbnailSupported } from "./rustThumbnails"

describe("rustThumbnails native NAPI-RS addon", () => {
    it("identifies supported raster image extensions and rejects video/vector formats", () => {
        expect(isRustThumbnailSupported("C:\\media\\worship.jpg")).toBe(true)
        expect(isRustThumbnailSupported("C:\\media\\bg.PNG")).toBe(true)
        expect(isRustThumbnailSupported("C:\\media\\slide.webp")).toBe(true)
        expect(isRustThumbnailSupported("C:\\media\\loop.mp4")).toBe(false)
        expect(isRustThumbnailSupported("C:\\media\\logo.svg")).toBe(false)
    })

    it("generates PNG thumbnails and compact JPEG buffers via Rust", async () => {
        const iconPath = path.join(process.cwd(), "public", "icon.png")
        const outPath = path.join(os.tmpdir(), `freeshow_rust_vitest_${Date.now()}.png`)

        try {
            const ok = await generateImageThumbnailNative(iconPath, outPath, 128)
            expect(ok).toBe(true)
            expect(fs.existsSync(outPath)).toBe(true)
            expect(fs.statSync(outPath).size).toBeGreaterThan(100)

            const jpeg = await generateRemoteJpegNative(iconPath, 128, 78)
            expect(jpeg).not.toBeNull()
            expect(jpeg!.length).toBeGreaterThan(100)
            expect(jpeg![0]).toBe(0xff)
            expect(jpeg![1]).toBe(0xd8)
        } finally {
            if (fs.existsSync(outPath)) fs.unlinkSync(outPath)
        }
    })

    it("falls back safely without throwing on missing files", async () => {
        const missing = path.join(os.tmpdir(), `does_not_exist_${Date.now()}.jpg`)
        expect(await generateImageThumbnailNative(missing, `${missing}.png`, 250)).toBe(false)
        expect(await generateRemoteJpegNative(missing, 640, 78)).toBeNull()
    })
})
