import path from "path"
import type { Main } from "../../types/IPC/Main"
import { ToMain } from "../../types/IPC/ToMain"
import type { SaveData } from "../../types/Save"
import { currentlyDeletedShows } from "../cloud/drive"
import { setLocalFileModified } from "../cloud/syncManager"
import { startBackup } from "../data/backup"
import { defaultSettings, defaultSyncedSettings } from "../data/defaults"
import { _store, safeStoreSet } from "../data/store"
import { sendMain, sendToMain } from "../IPC/main"
import { writeFilesAtomicNative, type RustAtomicFileWrite } from "../native/rustEngine"
import { deleteFile, doesPathExist, getDataFolderPath, parseShow, readFile, writeFile } from "../utils/files"
import { checkIfMatching, clone, wait } from "../utils/helpers"
import { renameShows } from "../utils/shows"

// Full-file stores that use real edit timestamps instead of file mtime for cloud sync comparison.
// Prevents sync writes from falsely flagging stores as newer.
const TRACK_FILE_MODIFIED = ["EVENTS", "THEMES", "MEDIA"]

let isSaving = false
export async function save(data: SaveData) {
    if (isSaving) return
    isSaving = true

    try {
        await saveData(data)
    } finally {
        isSaving = false
    }
}

async function saveData(data: SaveData) {
    // auto backup right after startup does not need to write again
    const isAutoBackupOnly = !!data.customTriggers?.backup && !!data.customTriggers?.isAutoBackup && !data.customTriggers?.autosave && !data.closeWhenFinished
    if (isAutoBackupOnly) {
        // write SETTINGS to disk on backup only to keep "special.autoBackupPrevious" up to date
        if (_store.SETTINGS && data.SETTINGS && isValidJSON(data.SETTINGS)) await safeStoreSet(_store.SETTINGS, data.SETTINGS, "SETTINGS")

        startBackup({ customTriggers: data.customTriggers }).catch((err) => console.error("Backup failed:", err))
        sendToMain(ToMain.SAVE2, { closeWhenFinished: false, customTriggers: data.customTriggers })
        return
    }

    const reset = !!data.customTriggers?.reset
    if (reset) {
        data.SETTINGS = clone(defaultSettings)
        data.SYNCED_SETTINGS = clone(defaultSyncedSettings)
    }

    // save to files
    for (const entry of Object.entries(_store)) {
        await storeData(entry as any)
    }
    async function storeData([key, store]: [keyof typeof _store, any]) {
        const newData = (data as any)[key]
        if (!newData || !isValidJSON(newData)) return

        let currentData
        try {
            currentData = store.store
        } catch {
            currentData = {}
        }
        if (checkIfMatching(currentData, newData)) return

        await safeStoreSet(store, newData, key)
        if (TRACK_FILE_MODIFIED.includes(key)) await setLocalFileModified(key, Date.now())

        if (reset) sendMain(key as Main, newData)
    }

    // Collect scripture (.fsb) and show (.show) writes in a single JSON serialization pass
    const pendingWrites: (RustAtomicFileWrite & { id: string })[] = []

    const scriptureFolderPath = getDataFolderPath("scriptures")
    if (data.scripturesCache) {
        for (const [id, value] of Object.entries(data.scripturesCache)) {
            if (!value) continue
            const serialized = safeStringify([id, value])
            if (!serialized) continue
            pendingWrites.push({
                id,
                path: path.join(scriptureFolderPath, value.name + ".fsb"),
                content: serialized
            })
        }
    }

    const showsPath = getDataFolderPath("shows")
    // rename shows before writing updated show contents
    if (data.renamedShows) {
        const renamedShows = data.renamedShows.filter(({ id }: { id: string }) => !data.deletedShows?.find((a) => a.id === id))
        await renameShows(renamedShows, showsPath)
    }

    if (data.showsCache) {
        for (const [id, value] of Object.entries(data.showsCache)) {
            if (!value) continue
            const serialized = safeStringify([id, value])
            if (!serialized) continue
            pendingWrites.push({
                id,
                path: path.join(showsPath, String(value.name || id) + ".show"),
                content: serialized
            })
        }
    }

    if (pendingWrites.length) {
        const rustResults = await writeFilesAtomicNative(pendingWrites.map(({ path: filePath, content }) => ({ path: filePath, content })))
        if (rustResults === null) {
            for (const item of pendingWrites) {
                writeFile(item.path, item.content, item.id)
            }
        } else {
            const failedPaths = new Set(rustResults.filter((r) => !r.ok).map((r) => r.path))
            if (failedPaths.size) {
                for (const item of pendingWrites) {
                    if (failedPaths.has(item.path)) {
                        writeFile(item.path, item.content, item.id)
                    }
                }
            }
        }
    }

    // delete shows
    if (data.deletedShows) data.deletedShows.forEach(deleteShow)
    function deleteShow({ name, id }: { name: string; id: string }) {
        if (!id || data.showsCache?.[id]) return

        const filePath: string = path.join(showsPath, (name || id) + ".show")
        if (!doesPathExist(filePath)) return

        // load file to double check the ID (as a new show with the same name might have been created)
        const jsonData = readFile(filePath) || "{}"
        const show = parseShow(jsonData)
        if (show?.[0] !== id) return

        deleteFile(filePath)

        // update cloud
        currentlyDeletedShows.push(id)
    }

    // SAVED

    if (data.customTriggers?.backup) startBackup({ customTriggers: data.customTriggers }).catch((err) => console.error("Backup failed:", err))

    if (data.closeWhenFinished) await wait(300) // make sure files are written before closing
    if (!reset) sendToMain(ToMain.SAVE2, { closeWhenFinished: data.closeWhenFinished, customTriggers: data.customTriggers })
}

function safeStringify(value: unknown): string | null {
    try {
        return JSON.stringify(value)
    } catch {
        return null
    }
}

function isValidJSON(object: any) {
    return safeStringify(object) !== null
}
