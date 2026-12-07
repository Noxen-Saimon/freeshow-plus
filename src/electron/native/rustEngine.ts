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

export interface RustScannedMediaTreeNode {
    path: string
    name: string
    isDir: boolean
    size: number
    modifiedMs: number
    createdMs: number
    extension: string
    files?: string[] | null
    noMedia?: boolean | null
    depth: number
}

export interface RustThumbnailBatchItem {
    inputPath: string
    outputPath: string
    maxWidth: number
}

export interface RustThumbnailBatchResult {
    inputPath: string
    outputPath: string
    ok: boolean
}

export interface RustAtomicFileWrite {
    path: string
    content: string
}

export interface RustAtomicWriteResult {
    path: string
    ok: boolean
    error?: string | null
}

export interface RustOnlineLyricCandidate {
    source: string
    key: string
    artist: string
    title: string
    originalQuery: string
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
    generateThumbnailsBatch: (items: RustThumbnailBatchItem[]) => Promise<RustThumbnailBatchResult[]>
    indexShows: (entries: RustShowIndexEntry[]) => Promise<number>
    indexShowsFromFolder: (folderPath: string) => Promise<number>
    searchShows: (query: string, archivedCategories?: string[], activeSubTab?: string | null, limit?: number) => Promise<RustShowSearchHit[]>
    indexBible: (bibleId: string, verses: RustBibleVerseEntry[]) => Promise<number>
    searchBible: (bibleId: string, query: string, bookFilter?: number | null, limit?: number) => Promise<RustBibleSearchHit[]>
    scanShowsFolder: (folderPath: string) => Promise<RustScannedShowMeta[]>
    scanMediaFolder: (folderPath: string) => Promise<RustScannedMediaEntry[]>
    scanMediaTree: (rootPaths: string[], maxDepth: number, captureFolderContent: boolean, mediaExtensions: string[]) => Promise<RustScannedMediaTreeNode[]>
    compressZipEntries: (entries: RustZipInputEntry[], outputPath: string) => Promise<boolean>
    decompressZipFile: (zipPath: string, outputMap?: Record<string, string>, asBuffer?: boolean) => Promise<RustZipExtractedEntry[]>
    writeFilesAtomic: (entries: RustAtomicFileWrite[]) => Promise<RustAtomicWriteResult[]>
    rankAndDedupeLyrics: (queryTitle: string, queryArtist: string, candidates: RustOnlineLyricCandidate[], limit?: number) => RustOnlineLyricCandidate[]
    cleanLyricHtml: (raw: string, source: string) => string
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

export async function indexShowsFromFolderNative(folderPath: string): Promise<number | null> {
    const addon = loadRustAddon()
    if (typeof addon?.indexShowsFromFolder !== "function") return null
    try {
        return await addon.indexShowsFromFolder(folderPath)
    } catch (err) {
        console.warn("Rust indexShowsFromFolder fallback:", err)
        return null
    }
}

export async function scanMediaTreeNative(rootPaths: string[], maxDepth: number, captureFolderContent: boolean, mediaExtensions: string[]): Promise<RustScannedMediaTreeNode[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.scanMediaTree !== "function") return null
    try {
        return await addon.scanMediaTree(rootPaths, maxDepth, captureFolderContent, mediaExtensions)
    } catch (err) {
        console.warn("Rust scanMediaTree fallback:", err)
        return null
    }
}

export async function generateThumbnailsBatchNative(items: RustThumbnailBatchItem[]): Promise<RustThumbnailBatchResult[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.generateThumbnailsBatch !== "function") return null
    if (!items.length) return []
    try {
        return await addon.generateThumbnailsBatch(items)
    } catch (err) {
        console.warn("Rust generateThumbnailsBatch fallback:", err)
        return null
    }
}

export async function writeFilesAtomicNative(entries: RustAtomicFileWrite[]): Promise<RustAtomicWriteResult[] | null> {
    const addon = loadRustAddon()
    if (typeof addon?.writeFilesAtomic !== "function") return null
    if (!entries.length) return []
    try {
        return await addon.writeFilesAtomic(entries)
    } catch (err) {
        console.warn("Rust writeFilesAtomic fallback:", err)
        return null
    }
}

export function rankAndDedupeLyricsNative(queryTitle: string, queryArtist: string, candidates: RustOnlineLyricCandidate[], limit = 15): RustOnlineLyricCandidate[] | null {
    const addon = loadRustAddon()
    if (typeof addon?.rankAndDedupeLyrics !== "function") return null
    try {
        return addon.rankAndDedupeLyrics(queryTitle, queryArtist, candidates, limit)
    } catch (err) {
        console.warn("Rust rankAndDedupeLyrics fallback:", err)
        return null
    }
}

export function cleanLyricHtmlNative(raw: string, source: string): string | null {
    const addon = loadRustAddon()
    if (typeof addon?.cleanLyricHtml !== "function") return null
    try {
        return addon.cleanLyricHtml(raw, source)
    } catch (err) {
        console.warn("Rust cleanLyricHtml fallback:", err)
        return null
    }
}
