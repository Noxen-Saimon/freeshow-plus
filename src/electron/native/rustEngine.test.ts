import fs from "fs"
import os from "os"
import path from "path"
import { afterAll, describe, expect, it } from "vitest"
import { compressZipEntriesNative, decompressZipFileNative, getRustEngineInfoNative, indexBibleNative, indexShowsNative, scanMediaFolderNative, scanShowsFolderNative, searchBibleNative, searchShowsNative } from "./rustEngine"

const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "freeshow-rust-engine-"))

afterAll(() => {
    fs.rmSync(tempDir, { recursive: true, force: true })
})

describe("rustEngine native modules", () => {
    it("reports version 0.2.0 and all 4 modules", () => {
        const info = getRustEngineInfoNative()
        expect(info).not.toBeNull()
        expect(info?.version).toBe("0.2.0")
        expect(info?.modules).toEqual(["Thumbnails", "Search", "Scanner", "ZIP"])
    })

    it("indexes and searches shows by number, title, lyrics, archive filter, and fuzzy typo", async () => {
        const count = await indexShowsNative([
            { id: "s1", name: "Bapa Engkau Sungguh Baik", category: "worship", number: "KJ10", ccli: "99881", lyrics: "Kasih-Mu melimpah di hidupku" },
            { id: "s2", name: "Lagu Arsip Lama", category: "archived", number: null, ccli: null, lyrics: "Kasih melimpah selamanya" }
        ])
        expect(count).toBe(2)

        const byNum = await searchShowsNative("kj10", [], null, 20)
        expect(byNum?.[0]).toEqual({ id: "s1", score: 100 })

        const byLyricsFiltered = await searchShowsNative("melimpah", ["archived"], null, 20)
        expect(byLyricsFiltered?.map((h) => h.id)).toEqual(["s1"])

        const byFuzzy = await searchShowsNative("bapa engkau sunguh baik", [], null, 20)
        expect(byFuzzy?.[0]?.id).toBe("s1")
    })

    it("indexes and searches local Bible verses with optional book filter", async () => {
        const count = await indexBibleNative("tb-test", [
            { book: 43, bookName: "Yohanes", chapter: 3, verse: 16, text: "Karena begitu besar kasih Allah akan dunia ini" },
            { book: 19, bookName: "Mazmur", chapter: 23, verse: 1, text: "TUHAN adalah gembalaku takkan kekurangan aku" }
        ])
        expect(count).toBe(2)

        const hits = await searchBibleNative("tb-test", "kasih allah", 43, 20)
        expect(hits).toHaveLength(1)
        expect(hits?.[0]?.reference).toBe("43.3.16")
    })

    it("scans shows and media folders in parallel and skips corrupt files", async () => {
        const showsDir = path.join(tempDir, "shows")
        fs.mkdirSync(showsDir, { recursive: true })
        fs.writeFileSync(path.join(showsDir, "Pujian Minggu.show"), JSON.stringify(["show-99", { name: "Pujian Minggu", category: "song", timestamps: { created: 10 }, slides: { a: { items: [{ lines: [{ text: [{ value: "Haleluya" }] }] }] } }, layouts: { l1: { slides: [{ id: "a" }] } } }]))
        fs.writeFileSync(path.join(showsDir, "Broken.show"), "{corrupt-json")

        const shows = await scanShowsFolderNative(showsDir)
        expect(shows).toHaveLength(1)
        expect(shows?.[0]?.id).toBe("show-99")
        expect(shows?.[0]?.hasContent).toBe(true)

        const media = await scanMediaFolderNative(showsDir)
        expect(media?.length).toBe(2)
    })

    it("compresses and decompresses ZIP archives natively", async () => {
        const zipOut = path.join(tempDir, "backup.zip")
        const ok = await compressZipEntriesNative([{ name: "SHOWS/Test.show", content: Buffer.from('["id1",{"name":"Test"}]', "utf8") }], zipOut)
        expect(ok).toBe(true)

        const extracted = await decompressZipFileNative(zipOut, undefined, false)
        expect(extracted).toHaveLength(1)
        expect(extracted?.[0]?.name).toBe("SHOWS/Test.show")
        expect(extracted?.[0]?.textContent).toBe('["id1",{"name":"Test"}]')
    })
})
