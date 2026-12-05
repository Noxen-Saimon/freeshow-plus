import { beforeEach, describe, expect, it, vi } from "vitest"

const storesMock = vi.hoisted(() => {
    const makeStore = <T>(initial: T) => {
        let value = initial
        return {
            set: (v: T) => (value = v),
            subscribe: (fn: (v: T) => void) => {
                fn(value)
                return () => undefined
            }
        }
    }

    return {
        dictionary: makeStore({}),
        language: makeStore("id"),
        projects: makeStore<Record<string, any>>({}),
        special: makeStore<{ default_project_name?: string }>({})
    }
})

vi.mock("../../stores", () => storesMock)
vi.mock("../../utils/language", () => ({
    translateText: (text: string) => text
}))

import { getDefaultProjectName, getProjectName, shouldPromptProjectDateChoice } from "./projectName"
import { dateToString, formatDateID, getDateAndTimeString, getNextWeekdayDate } from "./time"

describe("projectName & Indonesian date formatting", () => {
    beforeEach(() => {
        storesMock.dictionary.set({})
        storesMock.language.set("id")
        storesMock.projects.set({})
        storesMock.special.set({})
    })

    it("uses DD-MM-YYYY as default project name format", () => {
        expect(getDefaultProjectName()).toBe("{DD}-{MM}-{YYYY}")
    })

    it("generates today and upcoming Sunday project names in DD-MM-YYYY", () => {
        const saturday = new Date(2026, 11, 5, 14, 0, 0) // Saturday, 5 Dec 2026
        const sunday = getNextWeekdayDate(saturday, 0)

        expect(getProjectName("/", {}, saturday)).toBe("05-12-2026")
        expect(getProjectName("/", {}, sunday)).toBe("06-12-2026")
    })

    it("prompts for Pribadi vs Hari Minggu only on Mon-Sat when template uses date placeholders without D0-D7", () => {
        const saturday = new Date(2026, 11, 5)
        const sunday = new Date(2026, 11, 6)
        const monday = new Date(2026, 11, 7)

        expect(shouldPromptProjectDateChoice("{DD}-{MM}-{YYYY}", saturday)).toBe(true)
        expect(shouldPromptProjectDateChoice("{DD}-{MM}-{YYYY}", monday)).toBe(true)
        expect(shouldPromptProjectDateChoice("{DD}-{MM}-{YYYY}", sunday)).toBe(false)
        expect(shouldPromptProjectDateChoice("{D0}-{MM}-{YYYY}", saturday)).toBe(false)
        expect(shouldPromptProjectDateChoice("{D7}-{MM}-{YYYY}", saturday)).toBe(false)
        expect(shouldPromptProjectDateChoice("Ibadah Pemuda", saturday)).toBe(false)
    })

    it("deduplicates active projects in the same folder and ignores deleted projects", () => {
        const sunday = new Date(2026, 11, 6)
        storesMock.projects.set({
            p1: { name: "06-12-2026", parent: "/", deleted: false },
            p2: { name: "06-12-2026 (2)", parent: "/", deleted: true },
            p3: { name: "06-12-2026", parent: "/other", deleted: false }
        })

        expect(getProjectName("/", {}, sunday)).toBe("06-12-2026 (2)")
    })

    it("formats dates in Indonesian DD-MM-YYYY and DD-MM-YYYY HH:mm", () => {
        const d = new Date(2026, 0, 9, 8, 5, 0) // 9 Jan 2026 08:05
        expect(formatDateID(d)).toBe("09-01-2026")
        expect(dateToString(d, true)).toBe("09-01-2026")
        expect(getDateAndTimeString(d.getTime())).toBe("09-01-2026 08:05")
    })
})
