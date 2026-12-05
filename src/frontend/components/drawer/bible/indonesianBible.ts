export interface IndonesianBibleBook {
    number: number
    usfm: string
    name: string
    aliases: string[]
}

export const INDONESIAN_BIBLE_BOOKS: readonly IndonesianBibleBook[] = [
    { number: 1, usfm: "GEN", name: "Kejadian", aliases: ["kejadian", "kej"] },
    { number: 2, usfm: "EXO", name: "Keluaran", aliases: ["keluaran", "kel"] },
    { number: 3, usfm: "LEV", name: "Imamat", aliases: ["imamat", "im", "ima"] },
    { number: 4, usfm: "NUM", name: "Bilangan", aliases: ["bilangan", "bil"] },
    { number: 5, usfm: "DEU", name: "Ulangan", aliases: ["ulangan", "ul", "ula"] },
    { number: 6, usfm: "JOS", name: "Yosua", aliases: ["yosua", "yos"] },
    { number: 7, usfm: "JDG", name: "Hakim-hakim", aliases: ["hakim-hakim", "hakim hakim", "hakim", "hak"] },
    { number: 8, usfm: "RUT", name: "Rut", aliases: ["rut"] },
    { number: 9, usfm: "1SA", name: "1 Samuel", aliases: ["1 samuel", "1 sam", "1sam", "1samuel"] },
    { number: 10, usfm: "2SA", name: "2 Samuel", aliases: ["2 samuel", "2 sam", "2sam", "2samuel"] },
    { number: 11, usfm: "1KI", name: "1 Raja-raja", aliases: ["1 raja-raja", "1 raja raja", "1 raja", "1 raj", "1raj", "1raja"] },
    { number: 12, usfm: "2KI", name: "2 Raja-raja", aliases: ["2 raja-raja", "2 raja raja", "2 raja", "2 raj", "2raj", "2raja"] },
    { number: 13, usfm: "1CH", name: "1 Tawarikh", aliases: ["1 tawarikh", "1 taw", "1taw", "1tawarikh"] },
    { number: 14, usfm: "2CH", name: "2 Tawarikh", aliases: ["2 tawarikh", "2 taw", "2taw", "2tawarikh"] },
    { number: 15, usfm: "EZR", name: "Ezra", aliases: ["ezra", "ezr"] },
    { number: 16, usfm: "NEH", name: "Nehemia", aliases: ["nehemia", "neh"] },
    { number: 17, usfm: "EST", name: "Ester", aliases: ["ester", "est"] },
    { number: 18, usfm: "JOB", name: "Ayub", aliases: ["ayub", "ayb"] },
    { number: 19, usfm: "PSA", name: "Mazmur", aliases: ["mazmur", "mzm", "maz"] },
    { number: 20, usfm: "PRO", name: "Amsal", aliases: ["amsal", "ams"] },
    { number: 21, usfm: "ECC", name: "Pengkhotbah", aliases: ["pengkhotbah", "pkh", "pengkh", "pengk"] },
    { number: 22, usfm: "SNG", name: "Kidung Agung", aliases: ["kidung agung", "kidung", "kid", "ka"] },
    { number: 23, usfm: "ISA", name: "Yesaya", aliases: ["yesaya", "yes"] },
    { number: 24, usfm: "JER", name: "Yeremia", aliases: ["yeremia", "yer"] },
    { number: 25, usfm: "LAM", name: "Ratapan", aliases: ["ratapan", "rat"] },
    { number: 26, usfm: "EZK", name: "Yehezkiel", aliases: ["yehezkiel", "yeh"] },
    { number: 27, usfm: "DAN", name: "Daniel", aliases: ["daniel", "dan"] },
    { number: 28, usfm: "HOS", name: "Hosea", aliases: ["hosea", "hos"] },
    { number: 29, usfm: "JOL", name: "Yoel", aliases: ["yoel", "yl"] },
    { number: 30, usfm: "AMO", name: "Amos", aliases: ["amos", "am", "amo"] },
    { number: 31, usfm: "OBA", name: "Obaja", aliases: ["obaja", "ob", "oba"] },
    { number: 32, usfm: "JON", name: "Yunus", aliases: ["yunus", "yun"] },
    { number: 33, usfm: "MIC", name: "Mikha", aliases: ["mikha", "mi", "mik"] },
    { number: 34, usfm: "NAM", name: "Nahum", aliases: ["nahum", "nah"] },
    { number: 35, usfm: "HAB", name: "Habakuk", aliases: ["habakuk", "hab"] },
    { number: 36, usfm: "ZEP", name: "Zefanya", aliases: ["zefanya", "zef"] },
    { number: 37, usfm: "HAG", name: "Hagai", aliases: ["hagai", "hag"] },
    { number: 38, usfm: "ZEC", name: "Zakharia", aliases: ["zakharia", "za", "zak"] },
    { number: 39, usfm: "MAL", name: "Maleakhi", aliases: ["maleakhi", "mal"] },
    { number: 40, usfm: "MAT", name: "Matius", aliases: ["matius", "mat"] },
    { number: 41, usfm: "MRK", name: "Markus", aliases: ["markus", "mrk", "mar"] },
    { number: 42, usfm: "LUK", name: "Lukas", aliases: ["lukas", "luk"] },
    { number: 43, usfm: "JHN", name: "Yohanes", aliases: ["yohanes", "yoh"] },
    { number: 44, usfm: "ACT", name: "Kisah Para Rasul", aliases: ["kisah para rasul", "kisah rasul", "kisah", "kis", "kpr"] },
    { number: 45, usfm: "ROM", name: "Roma", aliases: ["roma", "rm", "rom"] },
    { number: 46, usfm: "1CO", name: "1 Korintus", aliases: ["1 korintus", "1 kor", "1kor", "1korintus"] },
    { number: 47, usfm: "2CO", name: "2 Korintus", aliases: ["2 korintus", "2 kor", "2kor", "2korintus"] },
    { number: 48, usfm: "GAL", name: "Galatia", aliases: ["galatia", "gal"] },
    { number: 49, usfm: "EPH", name: "Efesus", aliases: ["efesus", "ef", "efe"] },
    { number: 50, usfm: "PHP", name: "Filipi", aliases: ["filipi", "flp", "fil"] },
    { number: 51, usfm: "COL", name: "Kolose", aliases: ["kolose", "kol"] },
    { number: 52, usfm: "1TH", name: "1 Tesalonika", aliases: ["1 tesalonika", "1 tes", "1tes", "1tesalonika"] },
    { number: 53, usfm: "2TH", name: "2 Tesalonika", aliases: ["2 tesalonika", "2 tes", "2tes", "2tesalonika"] },
    { number: 54, usfm: "1TI", name: "1 Timotius", aliases: ["1 timotius", "1 tim", "1tim", "1timotius"] },
    { number: 55, usfm: "2TI", name: "2 Timotius", aliases: ["2 timotius", "2 tim", "2tim", "2timotius"] },
    { number: 56, usfm: "TIT", name: "Titus", aliases: ["titus", "tit"] },
    { number: 57, usfm: "PHM", name: "Filemon", aliases: ["filemon", "flm", "filem"] },
    { number: 58, usfm: "HEB", name: "Ibrani", aliases: ["ibrani", "ibr"] },
    { number: 59, usfm: "JAS", name: "Yakobus", aliases: ["yakobus", "yak"] },
    { number: 60, usfm: "1PE", name: "1 Petrus", aliases: ["1 petrus", "1 ptr", "1ptr", "1 pet", "1pet", "1petrus"] },
    { number: 61, usfm: "2PE", name: "2 Petrus", aliases: ["2 petrus", "2 ptr", "2ptr", "2 pet", "2pet", "2petrus"] },
    { number: 62, usfm: "1JN", name: "1 Yohanes", aliases: ["1 yohanes", "1 yoh", "1yoh", "1yohanes"] },
    { number: 63, usfm: "2JN", name: "2 Yohanes", aliases: ["2 yohanes", "2 yoh", "2yoh", "2yohanes"] },
    { number: 64, usfm: "3JN", name: "3 Yohanes", aliases: ["3 yohanes", "3 yoh", "3yoh", "3yohanes"] },
    { number: 65, usfm: "JUD", name: "Yudas", aliases: ["yudas", "yud"] },
    { number: 66, usfm: "REV", name: "Wahyu", aliases: ["wahyu", "why", "wah"] }
]

const BOOK_BY_NUMBER = new Map<number, IndonesianBibleBook>(INDONESIAN_BIBLE_BOOKS.map((book) => [book.number, book]))
const EXACT_ALIAS_MAP = new Map<string, number>()

function normalizeAliasKey(value: string): string {
    return value
        .trim()
        .toLowerCase()
        .replace(/^iii\b\.?\s*/, "3 ")
        .replace(/^ii\b\.?\s*/, "2 ")
        .replace(/^i\b\.?\s*/, "1 ")
        .replace(/^([1-3])\s*/, "$1 ")
        .replace(/[.\-_]+/g, " ")
        .replace(/\s+/g, " ")
        .trim()
}

for (const book of INDONESIAN_BIBLE_BOOKS) {
    EXACT_ALIAS_MAP.set(normalizeAliasKey(book.name), book.number)
    for (const alias of book.aliases) {
        EXACT_ALIAS_MAP.set(normalizeAliasKey(alias), book.number)
    }
}

export function findIndonesianBookNumber(rawBookPart: string, allowPrefix = false): number | null {
    const key = normalizeAliasKey(rawBookPart)
    if (!key) return null

    const exact = EXACT_ALIAS_MAP.get(key)
    if (exact !== undefined) return exact

    if (!allowPrefix) return null

    const compactKey = key.replace(/\s+/g, "")
    if (compactKey.length < 2 || /^[1-3]$/.test(compactKey)) return null

    const matches = INDONESIAN_BIBLE_BOOKS.filter((book) => {
        const canonical = normalizeAliasKey(book.name)
        return canonical.startsWith(key) || canonical.replace(/\s+/g, "").startsWith(compactKey)
    })

    return matches.length === 1 ? matches[0].number : null
}

function normalizeIndonesianRemainder(remainder: string): string {
    let cleaned = remainder
        .trim()
        .replace(/\bpasal\b/gi, " ")
        .replace(/\bayat\b/gi, ":")
        .replace(/\s*:\s*/g, ":")
        .replace(/\s+/g, " ")
        .trim()

    if (!cleaned.includes(":")) {
        cleaned = cleaned.replace(/^(\d+)\s*[.,]\s*(\d+)/, "$1:$2")
    }

    return cleaned
}

export function normalizeIndonesianBibleQuery(query: string, bibleData?: { data?: { books?: { number?: number; name?: string }[] } } | null): string | null {
    if (typeof query !== "string") return null
    const trimmed = query.trim()
    if (!trimmed) return null

    // Split leading book phrase from chapter/verse remainder (handles "1 Korintus 13:4", "Yohanes pasal 3 ayat 16", "Hakim-hakim 6:12")
    const match = trimmed.match(/^((?:[1-3]|i{1,3})\s*\.?\s*[a-zA-Z-]+(?:\s+[a-zA-Z-]+){0,2}?|[a-zA-Z-]+(?:\s+[a-zA-Z-]+){0,2}?)(?:\s+(?:pasal\s+)?(\d.*))?$/i)
    if (!match) return null

    const rawBookPart = match[1].trim()
    const rawRemainder = match[2] ? match[2].trim() : ""
    const hasRemainderOrTrailingSpace = !!rawRemainder || /\s$/.test(query)

    const bookNumber = findIndonesianBookNumber(rawBookPart, hasRemainderOrTrailingSpace) ?? findIndonesianBookNumber(rawBookPart, true)
    if (!bookNumber) return null

    const entry = BOOK_BY_NUMBER.get(bookNumber)
    if (!entry) return null

    const books = bibleData?.data?.books
    const matchedBook = books?.find((b) => Number(b.number) === bookNumber) || books?.[bookNumber - 1]
    const targetBook = matchedBook?.name || entry.usfm

    if (!rawRemainder) {
        return query.endsWith(" ") ? `${targetBook} ` : targetBook
    }

    const cleanRemainder = normalizeIndonesianRemainder(rawRemainder)
    return `${targetBook} ${cleanRemainder}`
}

export function bookSearchWithIndonesianFallback(bibleData: any, searchValue: string) {
    if (!bibleData?.bookSearch || typeof searchValue !== "string") return null

    const nativeResult = bibleData.bookSearch(searchValue)
    if (nativeResult?.book) return nativeResult

    const rewritten = normalizeIndonesianBibleQuery(searchValue, bibleData)
    if (!rewritten || rewritten.toLowerCase() === searchValue.trim().toLowerCase()) return nativeResult

    const fallbackResult = bibleData.bookSearch(rewritten)
    if (fallbackResult?.book) return fallbackResult

    return nativeResult
}
