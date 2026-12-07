import { writable } from "svelte/store"

export const wakeLockActive = writable(false)
export const wakeLockSupported = writable(typeof navigator !== "undefined" && "wakeLock" in navigator)

let sentinel: any = null
let desiredEnabled = true
let listenerAttached = false

async function acquire() {
    if (typeof navigator === "undefined" || !("wakeLock" in navigator)) {
        wakeLockSupported.set(false)
        wakeLockActive.set(false)
        return false
    }

    wakeLockSupported.set(true)
    try {
        sentinel = await (navigator as any).wakeLock.request("screen")
        wakeLockActive.set(true)
        sentinel?.addEventListener?.("release", () => {
            sentinel = null
            wakeLockActive.set(false)
        })
        return true
    } catch {
        // Browsers on plain HTTP LAN or background tabs may reject wake lock silently
        wakeLockActive.set(false)
        return false
    }
}

async function release() {
    try {
        if (sentinel) await sentinel.release()
    } catch {
        // ignore release errors
    } finally {
        sentinel = null
        wakeLockActive.set(false)
    }
}

function handleVisibilityChange() {
    if (document.visibilityState === "visible" && desiredEnabled && !sentinel) {
        void acquire()
    }
}

export function initWakeLock() {
    if (typeof document === "undefined") return () => {}

    const saved = localStorage.getItem("remote_wake_lock")
    desiredEnabled = saved !== "false"

    if (!listenerAttached) {
        document.addEventListener("visibilitychange", handleVisibilityChange)
        listenerAttached = true
    }

    if (desiredEnabled) void acquire()

    return () => {
        if (listenerAttached) {
            document.removeEventListener("visibilitychange", handleVisibilityChange)
            listenerAttached = false
        }
        void release()
    }
}

export async function toggleWakeLock() {
    if (sentinel) {
        desiredEnabled = false
        localStorage.setItem("remote_wake_lock", "false")
        await release()
        return
    }

    desiredEnabled = true
    localStorage.setItem("remote_wake_lock", "true")
    await acquire()
}
