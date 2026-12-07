import path from "path"
import { ToMain } from "../../types/IPC/ToMain"
import type { Show, Shows, TrimmedShow, TrimmedShows } from "../../types/Show"
import { sendToMain } from "../IPC/main"
import { indexShowsFromFolderNative, scanShowsFolderNative } from "../native/rustEngine"
import { deleteFile, getDataFolderPath, parseShow, readFile, readFileAsync, readFolder, readFolderAsync, renameFileAsync } from "./files"

export function getAllShows() {
    const showsPath = getDataFolderPath("shows")
    const filesInFolder: string[] = readFolder(showsPath).filter((a) => a.includes(".show") && a.length > 5)
    return filesInFolder
}

export async function renameShows(shows: { id: string; name: string; oldName: string }[], filePath: string) {
    await Promise.all(shows.map((show) => checkFile(show)))
    async function checkFile(show: { id: string; name: string; oldName: string }) {
        const oldName = show.oldName + ".show"
        const newName = (show.name || show.id) + ".show"

        await renameFileAsync(filePath, oldName, newName)
    }
}

// WIP duplicate of setShow.ts
export function trimShow(showCache: Show) {
    let show: TrimmedShow | null = null
    if (!showCache) return show

    show = {
        name: showCache.name,
        category: showCache.category,
        timestamps: showCache.timestamps,
        quickAccess: showCache.quickAccess || {}
    }
    if (showCache.origin) show.origin = showCache.origin
    if (showCache.private) show.private = true
    if (showCache.locked) show.locked = true

    return show
}

/// //

// let hasContent = !!Object.values(show.slides).find((slide) => slide.items.find((item) => item.lines?.find((line) => line.text?.find((text) => text.value?.length))))

function showHasLayoutContent(show: Show) {
    return !!Object.values(show.layouts || {}).find((layout) => layout.slides.length)
}

export function getShowTextContent(show: Show) {
    let textContent = ""
    Object.values(show.slides || {}).forEach((slide) => {
        if (!Array.isArray(slide.items)) return
        slide.items.forEach((item) => {
            if (!Array.isArray(item.lines)) return
            item.lines.forEach((line) => {
                if (!Array.isArray(line.text)) return
                line.text.forEach((text) => {
                    textContent += text.value || ""
                })
            })
        })
    })
    return textContent
}

/// //

export function deleteShows(data: { shows: { name: string; id: string }[] }) {
    const deleted: string[] = []

    const showsPath = getDataFolderPath("shows")

    data.shows.forEach(({ id, name }) => {
        name = (name || id) + ".show"
        const showPath: string = path.join(showsPath, name)
        deleteFile(showPath)
        deleted.push(name)
    })

    refreshAllShows()
    return { deleted }
}

export function deleteShowsNotIndexed(data: { shows: TrimmedShows }) {
    // get all names
    const names: string[] = Object.entries(data.shows).map(([id, { name }]) => (name || id) + ".show")

    const showsPath = getDataFolderPath("shows")

    // list all shows in folder
    const filesInFolder: string[] = readFolder(showsPath)
    if (!filesInFolder.length) return

    const deleted: string[] = []

    for (const name of filesInFolder) checkFile(name)
    function checkFile(name: string) {
        if (names.includes(name) || !name.includes(".show")) return

        const showPath: string = path.join(showsPath, name)
        deleteFile(showPath)
        deleted.push(name)
    }

    return { deleted }
}

function safeParseJson<T>(raw: string, fallback: T): T {
    try {
        return JSON.parse(raw) as T
    } catch {
        return fallback
    }
}

export async function refreshAllShows() {
    const showsPath = getDataFolderPath("shows")

    // Try parallel multi-core Rust scanner off the main thread first
    const nativeScanned = await scanShowsFolderNative(showsPath)
    if (nativeScanned !== null) {
        const rustShows: TrimmedShows = {}
        for (const item of nativeScanned) {
            const trimmed: TrimmedShow = {
                name: item.name,
                category: item.category ?? null,
                timestamps: safeParseJson(item.timestampsJson, { created: 0, modified: null, used: null }),
                quickAccess: safeParseJson(item.quickAccessJson, {})
            }
            if (item.origin) trimmed.origin = item.origin
            if (item.isPrivate) trimmed.private = true
            if (item.isLocked) trimmed.locked = true
            rustShows[item.id] = trimmed
        }

        if (Object.keys(rustShows).length) sendToMain(ToMain.REFRESH_SHOWS2, rustShows)
        void indexShowsFromFolderNative(showsPath)
        return
    }

    // Fallback to original JS scanner if native addon is unavailable
    const filesInFolder: string[] = readFolder(showsPath)
    if (!filesInFolder.length) return

    const newShows: TrimmedShows = {}

    for (const name of filesInFolder) loadFile(name)
    function loadFile(name: string) {
        if (!name.includes(".show")) return

        const showPath: string = path.join(showsPath, name)
        const show = parseShow(readFile(showPath))

        if (!show || !show[1]) return

        const trimmedShow = trimShow({ ...show[1], name: name.replace(".show", "") })
        if (trimmedShow) newShows[show[0]] = trimmedShow
    }

    if (!Object.keys(newShows).length) return
    sendToMain(ToMain.REFRESH_SHOWS2, newShows)
}

const BATCH_SIZE = 100
export async function getEmptyShows(data: { cached: Shows }) {
    const showsPath = getDataFolderPath("shows")

    // Fast path using parallel Rust scanner
    const nativeScanned = await scanShowsFolderNative(showsPath)
    if (nativeScanned !== null) {
        const rustEmptyShows: { id: string; name: string }[] = []
        for (const item of nativeScanned) {
            const cached = data.cached?.[item.id]
            if (cached) {
                const isEmpty = !showHasLayoutContent(cached) && !getShowTextContent(cached).trim()
                if (isEmpty) rustEmptyShows.push({ id: item.id, name: cached.name || item.name })
            } else if (!item.hasContent) {
                rustEmptyShows.push({ id: item.id, name: item.name })
            }
        }
        return rustEmptyShows
    }

    // Fallback to JS batch reader
    const filesInFolder: string[] = await readFolderAsync(showsPath)
    if (!filesInFolder.length) return []

    const emptyShows: { id: string; name: string }[] = []

    // process files in batches to avoid memory issues with thousands of files
    for (let i = 0; i < filesInFolder.length; i += BATCH_SIZE) {
        const batch = filesInFolder.slice(i, i + BATCH_SIZE)
        const results = await Promise.all(batch.map(loadFile))
        emptyShows.push(...results.filter((result): result is { id: string; name: string } => result !== null))
    }

    async function loadFile(name: string): Promise<{ id: string; name: string } | null> {
        if (!name.includes(".show")) return null

        const showPath: string = path.join(showsPath, name)
        const show = parseShow(await readFileAsync(showPath))
        if (!show || !show[1]) return null

        // replace stored data with new unsaved cached data
        if (data.cached?.[show[0]]) show[1] = data.cached[show[0]]
        // check that it is empty
        if (showHasLayoutContent(show[1]) || getShowTextContent(show[1]).length) return null

        return { id: show[0], name: name.replace(".show", "") }
    }

    return emptyShows
}
