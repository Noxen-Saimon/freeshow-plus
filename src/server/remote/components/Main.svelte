<script lang="ts">
    import { onMount } from "svelte"
    import Button from "../../common/components/Button.svelte"
    import Center from "../../common/components/Center.svelte"
    import Icon from "../../common/components/Icon.svelte"
    import Loading from "../../common/components/Loading.svelte"
    import Textarea from "../../common/components/Textarea.svelte"
    import TextInput from "../../common/components/TextInput.svelte"
    import { translate } from "../util/helpers"
    import { send } from "../util/socket"
    import { _set, active, activeProject, activeShow, activeTab, createShow, dictionary, isCleared, outShow, projects, projectsOpened, quickToolsOpen, scriptures, shows } from "../util/stores"
    import { initWakeLock } from "../util/wakeLock"

    // Phone mode components
    import Lyrics from "./pages/Lyrics.svelte"
    import Project from "./pages/Project.svelte"
    import Scripture from "./pages/Scripture.svelte"
    import Show from "./pages/Show.svelte"
    import ShowContent from "./pages/ShowContent.svelte"
    import Shows from "./pages/Shows.svelte"
    import Slide from "./pages/Slide.svelte"
    import PhoneHeader from "./phone/PhoneHeader.svelte"
    import PhoneLiveBar from "./phone/PhoneLiveBar.svelte"
    import PhoneNav from "./phone/PhoneNav.svelte"
    import QuickToolsSheet from "./phone/QuickToolsSheet.svelte"

    // Tablet mode component (lazy-loaded for performance)
    let TabletMode: any = null

    $: tab = $activeTab
    $: if (tab) _set("activeTab", tab)

    $: tabsDisabled = {
        project: $projects.length || $activeProject || true,
        show: $activeShow || ($active?.type || "show") !== "show",
        slide: $outShow || !$isCleared.all,
        scripture: Object.keys($scriptures).length,
        shows: $shows.length || true,
        lyrics: $outShow
    }

    // keyboard shortcuts
    function keydown(e: KeyboardEvent) {
        if ((e.target as HTMLElement)?.closest("textarea, input, select")) return

        if (e.key === " " || e.key.startsWith("Arrow") || e.key.startsWith("Page")) e.preventDefault()

        if ([" ", "ArrowRight", "PageDown"].includes(e.key)) send("API:next_slide")
        else if (["ArrowLeft", "PageUp"].includes(e.key)) send("API:previous_slide")
        else if (e.key === "Escape") {
            if ($quickToolsOpen) quickToolsOpen.set(false)
            else send("API:clear_all")
        }
    }

    // click when already focused
    function double(e: CustomEvent<string>) {
        let id = e.detail
        if (id === "shows") {
            ;(document.querySelector("#showSearch") as HTMLInputElement | null)?.focus()
        } else if (id === "project") {
            _set("projectsOpened", !$projectsOpened)
        } else if (id === "scripture") {
            tab = ""
            setTimeout(() => (tab = "scripture"))
        }
    }

    let newShowName = ""
    let newShowText = ""
    let previousCreateShow = false
    $: {
        if ($createShow && typeof $createShow === "string" && !previousCreateShow) {
            newShowName = $createShow
        }
        previousCreateShow = !!$createShow
    }

    function newShow() {
        if (!newShowText) {
            newShowFinish()
            return
        }

        send("API:create_show", { text: newShowText, name: newShowName })
        newShowFinish()
    }
    const updateName = (e: any) => (newShowName = e.target?.value)

    function newShowFinish() {
        newShowName = ""
        newShowText = ""
        createShow.set(false)
    }

    let isTablet = false
    let tabletLoading = false

    onMount(() => {
        const media = window.matchMedia("(min-width: 1000px)")
        isTablet = media.matches
        const listener = (e: MediaQueryListEvent) => {
            isTablet = e.matches
            if (e.matches && !TabletMode) loadTabletMode()
        }
        media.addEventListener("change", listener)

        if (isTablet) loadTabletMode()

        // Keep phone screen awake during worship operation
        const stopWakeLock = !isTablet ? initWakeLock() : () => {}

        return () => {
            media.removeEventListener("change", listener)
            stopWakeLock()
        }
    })

    async function loadTabletMode() {
        if (TabletMode || tabletLoading) return
        tabletLoading = true
        const module = await import("./tablet/TabletMode.svelte")
        TabletMode = module.default
        tabletLoading = false
    }
</script>

<svelte:window on:keydown={keydown} />

{#if isTablet}
    <section class="tabletMode">
        {#if TabletMode}
            <svelte:component this={TabletMode} />
        {:else}
            <Center><Loading /></Center>
        {/if}
    </section>
{:else}
    <section class="phoneMode justify">
        <PhoneHeader />

        <main class="content">
            {#if tab === "shows"}
                <Shows />
            {:else if tab === "scripture"}
                <Scripture />
            {:else if tab === "project"}
                <Project />
            {:else if tab === "show"}
                {#if ($active.type || "show") === "show"}
                    <Show />
                {:else}
                    <ShowContent />
                {/if}
            {:else if tab === "slide"}
                <Slide />
            {:else if tab === "lyrics"}
                <Lyrics />
            {/if}
        </main>

        <PhoneLiveBar />
        <PhoneNav bind:active={tab} disabled={tabsDisabled} on:double={double} />

        {#if $quickToolsOpen}
            <QuickToolsSheet />
        {/if}
    </section>
{/if}

{#if $createShow}
    <div class="fullscreen">
        <div style="display: flex; height: 50px; gap: 8px;">
            <Button on:click={() => createShow.set(false)} variant="outlined">
                <Icon id="back" size={1.6} />
            </Button>
            <TextInput placeholder={translate("main.unnamed", $dictionary)} value={newShowName} on:change={updateName} />
        </div>

        <Textarea style="width: 100%; flex: 1;" bind:value={newShowText} />

        <div style="display: flex; height: 48px;">
            <Button on:click={newShow} variant="contained" style="width: 100%;" center>
                <Icon id="add" right />
                <p style="font-size: 0.9em;">{translate("new.show", $dictionary)}</p>
            </Button>
        </div>
    </div>
{/if}

<style>
    .content {
        display: flex;
        flex-direction: column;
        flex: 1;
        overflow: hidden;
        min-height: 0;
        background: #000000;
    }

    .justify {
        height: 100%;
        display: flex;
        flex-direction: column;
        justify-content: space-between;
    }

    .phoneMode {
        display: flex;
        background: #000000;
        color: #f4f6fa;
    }

    .tabletMode {
        display: flex;
        height: 100%;
        justify-content: space-between;
    }

    .fullscreen {
        position: absolute;
        inset: 0;
        background-color: #000000;
        z-index: 99;
        display: flex;
        flex-direction: column;
        padding: max(16px, env(safe-area-inset-top, 16px)) 16px max(16px, env(safe-area-inset-bottom, 16px));
        gap: 14px;
    }
</style>
