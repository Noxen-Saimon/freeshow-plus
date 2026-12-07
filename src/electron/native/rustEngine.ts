import fs from "fs"
import path from "path"

export interface RustEngineInfo {
    version: string
    modules: string[]
    indexedShows: number
    indexedBibles: number
}

export interface RustShowIndexEntry {
    id: string
    name: string
    category?: string | null
    // eslint-disable-next-line id-blacklist
    number?: string | null
    ccli?: string | null
    lyrics?: string | null
}

export interface RustShowSearchHit {
    id: string
    score: number
}

export interface RustBibleVerseEntry {
    book: number
    bookName: string
    chapter: number
    verse: number
    text: string
}

export interface RustBibleSearchHit {
    book: number
    chapter: number
    verse: number
    reference: string
    referenceFull: string
    verseText: string
}

export interface RustScannedShowMeta {
    id: string
    name: string
    category?: string | null
    timestampsJson: string
    quickAccessJson: string
    origin?: string | null
    isPrivate: boolean
    isLocked: boolean
    hasContent: boolean
}

export interface RustScannedMediaEntry {
    name: string
    path: string
    isDir: boolean
    size: number
    modifiedMs: number
    extension: string
}

export interface RustZipInputEntry {
    name: string
    filePath?: string
    content?: Buffer
}

export interface RustZipExtractedEntry {
    name: string
    extension: string
    textContent?: string | null
    bufferContent?: Buffer | null
    writtenPath?: string | null
}

export interface RustNativeAddon {
    getRustEngineInfo: () => RustEngineInfo
    generateImageThumbnail: (inputPath: string, outputPath: string, maxWidth: number) => Promise<boolean>
    generateRemoteJpegBuffer: (inputPath: string, maxWidth: number, quality?: number) => Promise<Buffer>
    indexShows: (entries: RustShowIndexEntry[]) => Promise<number>
    searchShows: (query: string, archivedCategories?: string[], activeSubTab?: string | null, limit?: number) => Promise<RustShowSearchHit[]>
    indexBible: (bibleId: string, verses: RustBibleVerseEntry[]) => Promise<number>
    searchBible: (bibleId: string, query: string, bookFilter?: number | null, limit?: number) => Promise<RustBibleSearchHit[]>
    scanShowsFolder: (folderPath: string) => Promise<RustScannedShowMeta[]>
    scanMediaFolder: (folderPath: string) => Promise<RustScannedMediaEntry[]>
    compressZipEntries: (entries: RustZipInputEntry[], outputPath: string) => Promise<boolean>
    decompressZipFile: (zipPath: string, outputMap?: Record<string, string>, asBuffer?: boolean) => Promise<RustZipExtractedEntry[]>
}

let cachedAddon: RustNativeAddon | null | undefined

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

export function loadRustAddon(): RustNativeAddon | null {
    if (cachedAddon !== undefined) return cachedAddon

    for (const candidate of getCandidatePaths()) {
        try {
            if (!fs.existsSync(candidate)) continue
            // eslint-disable-next-line @typescript-eslint/no-var-requires
            const loaded = require(candidate) as RustNativeAddon
            if (typeof loaded?.generateImageThumbnail === "function") {
                cachedAddon = loaded
                return cachedAddon
            }
        } catch (err) {
            console.warn("Failed to load freeshow_rust.node from", candidate, err)
        }
    }

    cachedAddon = null
    return null
}

export function getRustEngineInfoNative(): RustEngineInfo | null {
    const addon = loadRustAddon()
    if (typeof addon?.getRustEngineInfo !== "function") return null
    try {
        return addon.getRustEngineInfo()
    } catch {
        return null
    }
}

export async function indexShowsNative(entries: RustShowIndexEntry[]): Promise<number | null> {
    const addon = loadRustAddon()
    if (typeof addon?.indexShows !== "function") return null
    try {
        const sanitized: RustShowIndexEntry[] = entries.map((entry) => ({
            id: entry.id,
            name: entry.name,
            category: entry.category ?? undefined,
            // eslint-disable-next-line id-blacklist
            number: entry.number ?? undefined,
            ccli: entry.ccli ?? undefined,
            lyrics: entry.lyrics ?? undefined
        }))
        return await addon.indexShows(sanitized)
    } catch (err) {
        console.warn("Rust indexShows fallback:", err)
        return null
    }
}

export async function searchShowsNative(query: string, archivedCategories: string[] = [], activeSubTab?: string | null, limit = 500): Promise<RustShowSearchHit[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.searchShows !== "function") return null
    try {
        return await addon.searchShows(query, archivedCategories, activeSubTab ?? undefined, limit)
    } catch (err) {
        console.warn("Rust searchShows fallback:", err)
        return null
    }
}

export async function indexBibleNative(bibleId: string, verses: RustBibleVerseEntry[]): Promise<number | null> {
    const addon = loadRustAddon()
    if (typeof addon?.indexBible !== "function") return null
    try {
        return await addon.indexBible(bibleId, verses)
    } catch (err) {
        console.warn("Rust indexBible fallback:", err)
        return null
    }
}

export async function searchBibleNative(bibleId: string, query: string, bookFilter?: number | null, limit = 100): Promise<RustBibleSearchHit[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.searchBible !== "function") return null
    try {
        return await addon.searchBible(bibleId, query, bookFilter ?? undefined, limit)
    } catch (err) {
        console.warn("Rust searchBible fallback:", err)
        return null
    }
}

export async function scanShowsFolderNative(folderPath: string): Promise<RustScannedShowMeta[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.scanShowsFolder !== "function") return null
    try {
        return await addon.scanShowsFolder(folderPath)
    } catch (err) {
        console.warn("Rust scanShowsFolder fallback:", err)
        return null
    }
}

export async function scanMediaFolderNative(folderPath: string): Promise<RustScannedMediaEntry[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.scanMediaFolder !== "function") return null
    try {
        return await addon.scanMediaFolder(folderPath)
    } catch (err) {
        console.warn("Rust scanMediaFolder fallback:", err)
        return null
    }
}

export async function compressZipEntriesNative(entries: RustZipInputEntry[], outputPath: string): Promise<boolean | null> {
    const addon = loadRustAddon()
    if (typeof addon?.compressZipEntries !== "function") return null
    return await addon.compressZipEntries(entries, outputPath)
}

export async function decompressZipFileNative(zipPath: string, outputMap?: Record<string, string>, asBuffer = false): Promise<RustZipExtractedEntry[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.decompressZipFile !== "function") return null
    return await addon.decompressZipFile(zipPath, outputMap, asBuffer)
}
