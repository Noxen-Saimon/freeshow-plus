<script lang="ts">
    import { createEventDispatcher, onMount } from "svelte"
    import { slide } from "svelte/transition"
    import Button from "../../../common/components/Button.svelte"
    import Icon from "../../../common/components/Icon.svelte"
    import { translate } from "../../util/helpers"
    import { send } from "../../util/socket"
    import { dictionary, isCleared, outData } from "../../util/stores"

    export let tablet: boolean = false
    export let locked: boolean = false
    export let outSlide: null | number = null

    let moreOptions: boolean = false

    onMount(() => send("API:get_cleared"))
    $: if (moreOptions) send("API:get_cleared")

    let dispatch = createEventDispatcher()
    function clear(id: string) {
        send(id)
        send("API:get_cleared")
        dispatch("clear")
    }

    $: type = $outData?.slide?.type
</script>

<div class="clear" class:tablet class:expanded={moreOptions && !tablet}>
    {#if moreOptions || tablet}
        <div class="more" style="display: flex;" in:slide={{ duration: tablet ? 0 : 200 }}>
            {#if type !== "pdf"}
                <Button
                    disabled={locked || $isCleared.background}
                    on:click={() => {
                        if (locked) return
                        clear("API:clear_background")
                    }}
                    red
                    dark
                    center
                    compact
                >
                    <Icon id="image" size={1.15} />
                    {#if !tablet}<span class="layer-lbl">BG</span>{/if}
                </Button>
            {/if}

            <Button
                disabled={locked || !(outSlide || !$isCleared.slide)}
                on:click={() => {
                    if (locked) return
                    clear("API:clear_slide")
                }}
                red
                dark
                center
                compact
            >
                <Icon id={type === "pdf" ? "background" : "slide"} size={1.15} />
                {#if !tablet}<span class="layer-lbl">Slide</span>{/if}
            </Button>

            <Button
                disabled={locked || $isCleared.overlays}
                on:click={() => {
                    if (locked) return
                    clear("API:clear_overlays")
                }}
                red
                dark
                center
                compact
            >
                <Icon id="overlays" size={1.15} />
                {#if !tablet}<span class="layer-lbl">Overlay</span>{/if}
            </Button>
        </div>
    {/if}

    <span class="clear-all-container" style="display: flex;">
        <Button class="clearAll" disabled={locked || !(outSlide || !$isCleared.all)} on:click={() => clear("API:clear_all")} red dark center>
            <Icon id="clear" size={1.2} />
            <span class="clear-text">{translate("clear.all", $dictionary, "Clear All")}</span>
        </Button>

        {#if !tablet}
            <Button class="expand-btn" disabled={locked || !(outSlide || !$isCleared.all)} on:click={() => (moreOptions = !moreOptions)} dark center compact aria-label="Opsi clear per layer">
                <Icon id="expand" style="transition: transform .2s;{moreOptions ? 'transform: rotate(180deg);' : ''}" size={1.15} white />
            </Button>
        {/if}
    </span>
</div>

<style>
    .clear {
        display: flex;
        flex-direction: column;
        width: 100%;
        gap: 6px;
        padding-bottom: 0;
    }

    .clear :global(button) {
        width: 100%;
        flex: 1;
        min-height: 46px;
        touch-action: manipulation;
    }

    .clear .more {
        gap: 6px;
        padding: 0;
    }

    .clear .more :global(button) {
        width: auto;
        flex: 1;
        border-radius: 10px !important;
        border: 1px solid rgba(239, 68, 68, 0.35) !important;
        background-color: #2a0d10 !important;
        color: #fecaca !important;
        min-height: 42px !important;
    }

    .layer-lbl {
        font-size: 0.78rem;
        font-weight: 700;
        color: #fecaca;
    }

    .clear-all-container {
        gap: 6px;
    }

    .clear-all-container :global(.expand-btn) {
        flex: 0 0 46px !important;
        width: 46px !important;
        border-radius: 12px !important;
        background-color: #161b26 !important;
        border: 1px solid #263042 !important;
    }

    .clear :global(.clearAll) {
        padding: 0.65rem 1rem !important;
        font-size: 0.94rem !important;
        font-family: inherit !important;
        background-color: #7f1d1d !important;
        border: 1px solid #b91c1c !important;
        border-radius: 12px !important;
        color: #ffffff !important;
        min-height: 46px !important;
        display: flex !important;
        align-items: center !important;
        touch-action: manipulation;
    }

    .clear :global(.clearAll) :global(svg) {
        width: 19px;
        height: 19px;
        fill: #ffffff !important;
        margin-inline-end: 6px;
        flex-shrink: 0;
    }

    :global(.clearAll) .clear-text {
        color: #ffffff !important;
        font-weight: 700;
        line-height: 1.2;
    }

    .clear.tablet {
        flex-direction: column-reverse;
    }

    .clear.tablet .more {
        padding: 4px 8px 4px;
    }

    .clear.tablet .clear-all-container {
        padding: 8px 8px 0 8px;
    }

    .clear.tablet :global(.clearAll) {
        border-radius: 8px !important;
    }
</style>
