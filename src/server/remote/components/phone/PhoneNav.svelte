<script lang="ts">
    import { createEventDispatcher } from "svelte"
    import Icon from "../../../common/components/Icon.svelte"
    import { isCleared } from "../../util/stores"

    export let active: string
    export let disabled: Record<string, any> = {}

    const dispatch = createEventDispatcher<{ double: string }>()

    const navItems = [
        { id: "project", label: "Project", icon: "project" },
        { id: "show", label: "Show", icon: "show" },
        { id: "slide", label: "Live", icon: "live" },
        { id: "scripture", label: "Alkitab", icon: "scripture" },
        { id: "shows", label: "Cari", icon: "search" }
    ]

    function selectTab(id: string) {
        if (!disabled[id]) return
        if (active === id) {
            dispatch("double", id)
            return
        }
        active = id
    }
</script>

<nav class="phone-nav" aria-label="Navigasi Utama">
    {#each navItems as item (item.id)}
        {@const isActive = active === item.id}
        {@const isDisabled = !disabled[item.id]}
        {@const showLiveMark = item.id === "slide" && !$isCleared.all}
        <button type="button" class="nav-item" class:active={isActive} disabled={isDisabled} aria-current={isActive ? "page" : undefined} on:click={() => selectTab(item.id)}>
            <span class="indicator" aria-hidden="true"></span>
            <span class="icon-wrap" aria-hidden="true">
                <Icon id={item.icon} size={1.3} />
                {#if showLiveMark}
                    <span class="tally-mark"></span>
                {/if}
            </span>
            <span class="label">{item.label}</span>
        </button>
    {/each}
</nav>

<style>
    .phone-nav {
        display: grid;
        grid-template-columns: repeat(5, 1fr);
        background: #000000;
        border-top: 1px solid #262626;
        padding: 2px 4px max(6px, env(safe-area-inset-bottom, 0px));
        gap: 2px;
        flex-shrink: 0;
        z-index: 20;
        touch-action: manipulation;
    }

    .nav-item {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        gap: 4px;
        min-height: 54px;
        padding: 6px 2px 4px;
        background: transparent;
        border: none;
        border-radius: 4px;
        color: #a3a3a3;
        touch-action: manipulation;
    }

    .nav-item :global(svg) {
        fill: currentColor !important;
    }

    .nav-item.active {
        color: #f5a623;
    }

    .nav-item:hover:not(:disabled) {
        background: #111111;
    }

    .nav-item:active:not(:disabled) {
        background: #1a1a1a;
    }

    .nav-item:disabled {
        opacity: 0.35;
    }

    .indicator {
        position: absolute;
        top: 0;
        left: 16%;
        right: 16%;
        height: 2px;
        background: transparent;
    }

    .nav-item.active .indicator {
        background: #f5a623;
    }

    .icon-wrap {
        position: relative;
        display: inline-flex;
        align-items: center;
        justify-content: center;
        height: 22px;
    }

    .tally-mark {
        position: absolute;
        top: -2px;
        right: -6px;
        width: 7px;
        height: 7px;
        border-radius: 2px;
        background: #b91c1c;
        border: 1px solid #000000;
    }

    .label {
        font-size: 0.72rem;
        font-weight: 600;
        line-height: 1.1;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        max-width: 100%;
    }
</style>
