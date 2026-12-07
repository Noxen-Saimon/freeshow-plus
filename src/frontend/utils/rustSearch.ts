import { get } from "svelte/store"
import { Main } from "../../types/IPC/Main"
import type { ShowList } from "../../types/Show"
import { requestMain } from "../IPC/main"
import { categories, drawerTabsData, shows, textCache } from "../stores"
import { showSearch } from "./search"

let rustShowsIndexed = false
let syncTimer: ReturnType<typeof setTimeout> | null = null
let watcherStarted = false
const indexedBibleIds = new Set<string>()

export async function indexShowsFromDiskToRust(): Promise<number | null> {
    try {
        const count = await requestMain(Main.RUST_INDEX_SHOWS_FROM_DISK)
        if (typeof count === "number" && count > 0) {
            rustShowsIndexed = true
        }
        return count
    } catch {
        return null
    }
}

export async function syncShowsToRustIndex(): Promise<number | null> {
    try {
        const allShows = get(shows) || {}
        const cache = get(textCache) || {}
        const entries = Object.entries(allShows)
            .filter(([, s]) => Boolean(s?.name))
            .map(([id, s]) => ({
                id,
                name: s.name || "",
                category: s.category ?? null,
                number: s.quickAccess?.number ?? null,
                ccli: s.quickAccess?.metadata?.CCLI ? String(s.quickAccess.metadata.CCLI) : null,
                lyrics: cache[id] ?? null
            }))

        if (!entries.length) return 0
        const count = await requestMain(Main.RUST_INDEX_SHOWS, { entries })
        if (typeof count === "number" && count > 0) {
            rustShowsIndexed = true
            return count
        }
        return count
    } catch {
        return null
    }
}

function scheduleRustIndexSync() {
    if (syncTimer) clearTimeout(syncTimer)
    syncTimer = setTimeout(() => {
        syncTimer = null
        void syncShowsToRustIndex()
    }, 600)
}

export function initRustSearchSync() {
    if (watcherStarted) return
    watcherStarted = true

    // Direct parallel disk index at startup avoids shipping all lyrics over IPC
    void indexShowsFromDiskToRust()

    let initializedShows = false
    let initializedText = false
    shows.subscribe(() => {
        if (!initializedShows) {
            initializedShows = true
            return
        }
        scheduleRustIndexSync()
    })
    textCache.subscribe(() => {
        if (!initializedText) {
            initializedText = true
            return
        }
        scheduleRustIndexSync()
    })
}

export async function searchShowsWithRustFallback(query: string, allShows: ShowList[], limit = 500): Promise<{ id: string; match: number }[]> {
    const trimmed = query.trim()
    if (!trimmed) return []

    if (rustShowsIndexed) {
        try {
            const categoriesData = get(categories) || {}
            const archivedCategories = Object.entries(categoriesData)
                .filter(([, c]) => c?.isArchive)
                .map(([id]) => id)
            const activeSubTab = get(drawerTabsData)?.shows?.activeSubTab ?? null

            const hits = await requestMain(Main.RUST_SEARCH_SHOWS, {
                query: trimmed,
                archivedCategories,
                activeSubTab,
                limit
            })

            if (Array.isArray(hits)) {
                return hits.map((h) => ({ id: h.id, match: h.score }))
            }
        } catch {
            // Fall through to JS search
        }
    }

    const matches = showSearch(trimmed, allShows)
    return matches.slice(0, limit).map((s) => ({ id: s.id, match: s.match || 0 }))
}

export async function indexLocalBibleToRust(bibleId: string, bibleData: { books?: any[] }): Promise<boolean> {
    if (!bibleId || indexedBibleIds.has(bibleId) || !Array.isArray(bibleData?.books)) return indexedBibleIds.has(bibleId)

    const verses: { book: number; bookName: string; chapter: number; verse: number; text: string }[] = []
    for (let bi = 0; bi < bibleData.books.length; bi++) {
        const book = bibleData.books[bi]
        const bookNum = Number(book?.number) || bi + 1
        const bookName = String(book?.name || "")
        const chapters = Array.isArray(book?.chapters) ? book.chapters : []
        for (let ci = 0; ci < chapters.length; ci++) {
            const chapter = chapters[ci]
            const chapterNum = Number(chapter?.number) || ci + 1
            const verseArr = Array.isArray(chapter?.verses) ? chapter.verses : []
            for (let vi = 0; vi < verseArr.length; vi++) {
                const verse = verseArr[vi]
                const verseNum = Number(verse?.number) || vi + 1
                const text = String(verse?.text || verse?.value || "")
                if (text) verses.push({ book: bookNum, bookName, chapter: chapterNum, verse: verseNum, text })
            }
        }
    }

    if (!verses.length) return false

    try {
        const count = await requestMain(Main.RUST_INDEX_BIBLE, { bibleId, verses })
        if (typeof count === "number" && count > 0) {
            indexedBibleIds.add(bibleId)
            return true
        }
    } catch {
        // Fallback to JS search
    }
    return false
}

export async function searchLocalBibleWithRust(bibleId: string, bibleData: { books?: any[] }, query: string, bookFilter?: number | null, limit = 100) {
    const ready = await indexLocalBibleToRust(bibleId, bibleData)
    if (!ready) return null
    try {
        return await requestMain(Main.RUST_SEARCH_BIBLE, {
            bibleId,
            query,
            bookFilter: bookFilter ?? null,
            limit
        })
    } catch {
        return null
    }
}
