import { get } from "svelte/store"
import { dictionary, projects, special } from "../../stores"
import { translateText } from "../../utils/language"
import { addZero, getMonthName, getNextWeekdayDate, getWeekday, getWeekNumber } from "./time"

export const projectReplacers = [
    { id: "DD", title: translateText("calendar.day"), value: (date: Date) => addZero(date.getDate()) },
    { id: "MM", title: translateText("calendar.month"), value: (date: Date) => addZero(date.getMonth() + 1) },
    { id: "YY", title: translateText("calendar.year"), value: (date: Date) => date.getFullYear().toString().slice(-2) },
    { id: "YYYY", title: "Full year", value: (date: Date) => date.getFullYear() },
    { id: "hh", title: "Hours", value: (date: Date) => date.getHours() },
    { id: "mm", title: "Minutes", value: (date: Date) => date.getMinutes() },
    { id: "weeknum", title: "Week number", value: (date: Date) => getWeekNumber(date) },
    { id: "weekday", title: "Weekday", value: (date: Date) => getWeekday(date.getDay(), get(dictionary), true) },
    { id: "monthname", title: "Name of month", value: (date: Date) => getMonthName(date.getMonth(), get(dictionary), true) },

    { id: "D0", title: "Next Sunday", value: (date: Date) => addZero(getNextWeekdayDate(date, 0).getDate()) },
    { id: "D1", title: "Next Monday", value: (date: Date) => addZero(getNextWeekdayDate(date, 1).getDate()) },
    { id: "D2", title: "Next Tuesday", value: (date: Date) => addZero(getNextWeekdayDate(date, 2).getDate()) },
    { id: "D3", title: "Next Wednesday", value: (date: Date) => addZero(getNextWeekdayDate(date, 3).getDate()) },
    { id: "D4", title: "Next Thursday", value: (date: Date) => addZero(getNextWeekdayDate(date, 4).getDate()) },
    { id: "D5", title: "Next Friday", value: (date: Date) => addZero(getNextWeekdayDate(date, 5).getDate()) },
    { id: "D6", title: "Next Saturday", value: (date: Date) => addZero(getNextWeekdayDate(date, 6).getDate()) },
    { id: "D7", title: "Next Sunday", value: (date: Date) => addZero(getNextWeekdayDate(date, 0).getDate()) }
]

export const DEFAULT_PROJECT_NAME = "{DD}-{MM}-{YYYY}"

export function getDefaultProjectName(): string {
    return DEFAULT_PROJECT_NAME
}

export function getUpcomingSundayDate(currentDate: Date): Date {
    const result = new Date(currentDate)
    const daysToAdd = currentDate.getDay() === 0 ? 7 : 7 - currentDate.getDay()
    result.setDate(result.getDate() + daysToAdd)
    return result
}

export function shouldPromptProjectDateChoice(nameTemplate: string): boolean {
    if (!nameTemplate || !nameTemplate.includes("{")) return false
    if (/{D[0-7]}/.test(nameTemplate)) return false
    return true
}

export function getProjectName(parentFolder = "", updater: { default_project_name?: string } = get(special), baseDate?: Date): string {
    const defaultName = updater?.default_project_name ?? getDefaultProjectName()
    let date = baseDate ? new Date(baseDate) : new Date()

    // use Dnum date if it exists
    const dNumMatch = defaultName.match(/{D[0-7]}/)
    const dNum = dNumMatch ? parseInt(dNumMatch[0][2], 10) : null
    if (dNum !== null) date = getNextWeekdayDate(date, dNum === 7 ? 0 : dNum)

    const replaceDate = (targetDate: Date) => projectReplacers.reduce((acc, a) => acc.replaceAll(`{${a.id}}`, String(a.value(targetDate))), defaultName)
    let name = replaceDate(date)

    // if a project in the same folder with the same name exists, append a number to make it unique (or get next available dNum date)
    const projectsInFolder = Object.values(get(projects)).filter((project) => !project?.deleted && (!parentFolder || project.parent === parentFolder))
    const names = new Set(projectsInFolder.map((project) => project.name))
    if (dNum !== null) {
        while (names.has(name)) {
            date.setDate(date.getDate() + 7)
            name = replaceDate(date)
        }
    } else if (names.has(name)) {
        let num = 2
        while (names.has(`${name} (${num})`)) num++
        name = `${name} (${num})`
    }

    return name
}
