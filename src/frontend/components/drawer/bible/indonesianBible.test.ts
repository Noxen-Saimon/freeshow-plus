import { describe, expect, it } from "vitest"
import { bookSearchWithIndonesianFallback, findIndonesianBookNumber, INDONESIAN_BIBLE_BOOKS, normalizeIndonesianBibleQuery } from "./indonesianBible"

function createMockEnglishBible() {
    const names = [
        "Genesis",
        "Exodus",
        "Leviticus",
        "Numbers",
        "Deuteronomy",
        "Joshua",
        "Judges",
        "Ruth",
        "1 Samuel",
        "2 Samuel",
        "1 Kings",
        "2 Kings",
        "1 Chronicles",
        "2 Chronicles",
        "Ezra",
        "Nehemiah",
        "Esther",
        "Job",
        "Psalms",
        "Proverbs",
        "Ecclesiastes",
        "Song of Solomon",
        "Isaiah",
        "Jeremiah",
        "Lamentations",
        "Ezekiel",
        "Daniel",
        "Hosea",
        "Joel",
        "Amos",
        "Obadiah",
        "Jonah",
        "Micah",
        "Nahum",
        "Habakkuk",
        "Zephaniah",
        "Haggai",
        "Zechariah",
        "Malachi",
        "Matthew",
        "Mark",
        "Luke",
        "John",
        "Acts",
        "Romans",
        "1 Corinthians",
        "2 Corinthians",
        "Galatians",
        "Ephesians",
        "Philippians",
        "Colossians",
        "1 Thessalonians",
        "2 Thessalonians",
        "1 Timothy",
        "2 Timothy",
        "Titus",
        "Philemon",
        "Hebrews",
        "James",
        "1 Peter",
        "2 Peter",
        "1 John",
        "2 John",
        "3 John",
        "Jude",
        "Revelation"
    ]

    const books = names.map((name, idx) => ({ number: idx + 1, name }))

    return {
        data: { books },
        bookSearch(query: string) {
            const m = query.trim().match(/^(.+?)(?:\s+(\d+)(?::(\d+)(?:-(\d+))?)?)?$/)
            if (!m) return { autocompleted: query, book: 0, chapter: 0, verses: [] as number[] }
            const bookPart = m[1].toLowerCase()
            const found = books.find((b) => b.name.toLowerCase() === bookPart)
            if (!found) return { autocompleted: query, book: 0, chapter: 0, verses: [] as number[] }
            const chapter = m[2] ? Number(m[2]) : 0
            const startV = m[3] ? Number(m[3]) : 0
            const endV = m[4] ? Number(m[4]) : startV
            const verses = startV ? Array.from({ length: endV - startV + 1 }, (_, i) => startV + i) : []
            return { autocompleted: query.trim(), book: found.number, chapter, verses }
        }
    }
}

describe("indonesianBible", () => {
    it("contains all 66 canonical books", () => {
        expect(INDONESIAN_BIBLE_BOOKS).toHaveLength(66)
        expect(INDONESIAN_BIBLE_BOOKS[0].name).toBe("Kejadian")
        expect(INDONESIAN_BIBLE_BOOKS[65].name).toBe("Wahyu")
    })

    it("resolves Indonesian full names, LAI abbreviations, and Roman numerals", () => {
        expect(findIndonesianBookNumber("Kej")).toBe(1)
        expect(findIndonesianBookNumber("Hakim-hakim")).toBe(7)
        expect(findIndonesianBookNumber("Mzm")).toBe(19)
        expect(findIndonesianBookNumber("Yoh")).toBe(43)
        expect(findIndonesianBookNumber("Kisah Para Rasul")).toBe(44)
        expect(findIndonesianBookNumber("1 Kor")).toBe(46)
        expect(findIndonesianBookNumber("II Kor")).toBe(47)
        expect(findIndonesianBookNumber("Why")).toBe(66)
        expect(findIndonesianBookNumber("yo", true)).toBeNull() // ambiguous across Yoel/Yosua/Yohanes
    })

    it("rewrites Indonesian references onto loaded Bible book names and normalizes pasal/ayat/dot", () => {
        const bible = createMockEnglishBible()

        expect(normalizeIndonesianBibleQuery("Yoh 3:16", bible)).toBe("John 3:16")
        expect(normalizeIndonesianBibleQuery("Yohanes 3.16", bible)).toBe("John 3:16")
        expect(normalizeIndonesianBibleQuery("Yohanes pasal 3 ayat 16", bible)).toBe("John 3:16")
        expect(normalizeIndonesianBibleQuery("1 Korintus 13:4-7", bible)).toBe("1 Corinthians 13:4-7")
        expect(normalizeIndonesianBibleQuery("Kis 2:1", bible)).toBe("Acts 2:1")
        expect(normalizeIndonesianBibleQuery("Mzm 23:1", bible)).toBe("Psalms 23:1")
        expect(normalizeIndonesianBibleQuery("Why 21:4", bible)).toBe("Revelation 21:4")
    })

    it("falls back to Indonesian resolution while keeping native English queries intact", () => {
        const bible = createMockEnglishBible()

        expect(bookSearchWithIndonesianFallback(bible, "John 3:16")).toMatchObject({ book: 43, chapter: 3, verses: [16] })
        expect(bookSearchWithIndonesianFallback(bible, "Yoh 3:16")).toMatchObject({ book: 43, chapter: 3, verses: [16] })
        expect(bookSearchWithIndonesianFallback(bible, "1 Kor 13:4-7")).toMatchObject({ book: 46, chapter: 13, verses: [4, 5, 6, 7] })
        expect(bookSearchWithIndonesianFallback(bible, "Kej 1:1")).toMatchObject({ book: 1, chapter: 1, verses: [1] })
    })
})
