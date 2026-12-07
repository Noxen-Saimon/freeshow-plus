<script lang="ts">
    import Icon from "../../common/components/Icon.svelte"
    import { getValue } from "../../common/util/helpers"
    import { translate } from "../util/helpers"
    import { send } from "../util/socket"
    import { _get, _update, dictionary, password } from "../util/stores"

    const freeshowLogo = new URL("../../../../public/import-logos/freeshow.webp", import.meta.url).href

    let showPassword = false

    function submit() {
        const pwd = _get("password").stored
        if (!pwd.trim()) return
        _update("password", "stored", pwd)
        send("ACCESS", pwd)
    }
</script>

<main class="auth-page">
    <section class="panel" aria-labelledby="auth-heading">
        <header class="brand">
            <img class="logo" src={freeshowLogo} alt="FreeShow" width="44" height="44" fetchpriority="high" draggable="false" />
            <div class="brand-text">
                <h1 id="auth-heading">FreeShow Remote</h1>
                <p class="subtitle">Kontrol proyeksi dari jaringan lokal</p>
            </div>
        </header>

        <form on:submit|preventDefault={submit} class="auth-form">
            <div class="field-group">
                <label class="field-label" for="password-input">{translate("remote.password", $dictionary, "Kata Sandi")}</label>
                <div class="field">
                    <span class="icon" aria-hidden="true">
                        <Icon id="locked" size={1.1} white />
                    </span>
                    <input id="password-input" class="input" type={showPassword ? "text" : "password"} name="password" autocomplete="current-password" placeholder={translate("remote.password", $dictionary, "Masukkan kata sandi")} on:input={(e) => _update("password", "stored", getValue(e))} on:change={(e) => _update("password", "stored", getValue(e))} value={$password.stored} />
                    <button type="button" class="toggle-vis" on:click={() => (showPassword = !showPassword)} aria-pressed={showPassword}>
                        {showPassword ? "Tutup" : "Lihat"}
                    </button>
                </div>
            </div>

            <button type="submit" class="submit-button" disabled={!$password.stored.trim()}>
                {translate("remote.submit", $dictionary, "Buka Konsol")}
            </button>
        </form>
    </section>
</main>

<style>
    .auth-page {
        height: 100%;
        width: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: max(20px, env(safe-area-inset-top)) 18px max(20px, env(safe-area-inset-bottom));
        background: #000000;
        color: #ffffff;
    }

    .panel {
        width: min(400px, 100%);
        display: flex;
        flex-direction: column;
        gap: 24px;
        padding: 24px 20px;
        border-radius: 6px;
        background: #111111;
        border: 1px solid #333333;
    }

    .brand {
        display: flex;
        gap: 14px;
        align-items: center;
        padding-bottom: 16px;
        border-bottom: 1px solid #262626;
    }

    .logo {
        width: 44px;
        height: 44px;
        object-fit: contain;
        flex-shrink: 0;
        display: block;
    }

    .brand-text {
        display: flex;
        flex-direction: column;
        gap: 3px;
        text-align: left;
    }

    h1 {
        margin: 0;
        padding: 0;
        font-size: 1.25rem;
        font-weight: 700;
        color: #ffffff;
        text-align: left;
        letter-spacing: -0.01em;
    }

    .subtitle {
        font-size: 0.85rem;
        color: #a3a3a3;
    }

    .auth-form {
        display: flex;
        flex-direction: column;
        gap: 18px;
    }

    .field-group {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .field-label {
        font-size: 0.88rem;
        font-weight: 600;
        color: #ffffff;
    }

    .field {
        position: relative;
        display: flex;
        align-items: center;
    }

    .icon {
        position: absolute;
        left: 14px;
        display: flex;
        align-items: center;
        justify-content: center;
        pointer-events: none;
    }

    .icon :global(svg) {
        fill: #a3a3a3 !important;
    }

    .input {
        width: 100%;
        min-height: 50px;
        background: #000000;
        color: #ffffff;
        padding: 12px 72px 12px 42px;
        border: 1px solid #5e5e5e;
        border-radius: 6px;
        font-size: 1rem;
        font-family: inherit;
    }

    .input:focus-visible {
        outline: 2px solid #f5a623;
        outline-offset: 0;
        border-color: #f5a623;
    }

    .input::placeholder {
        color: #a3a3a3;
    }

    .toggle-vis {
        position: absolute;
        right: 6px;
        min-width: 52px;
        min-height: 38px;
        padding: 0 10px;
        border: 1px solid transparent;
        border-radius: 4px;
        background: transparent;
        color: #a3a3a3;
        font-size: 0.84rem;
        font-weight: 600;
    }

    .toggle-vis:hover,
    .toggle-vis:active {
        background: #1f1f1f;
        color: #ffffff;
    }

    .submit-button {
        width: 100%;
        min-height: 52px;
        padding: 14px 18px;
        background: #f5a623;
        color: #000000;
        border: none;
        border-radius: 10px;
        font-family: inherit;
        font-size: 1rem;
        font-weight: 700;
    }

    .submit-button:hover:not(:disabled) {
        background: #fbbf24;
    }

    .submit-button:active:not(:disabled) {
        transform: scale(0.99);
    }

    .submit-button:disabled {
        opacity: 0.4;
    }
</style>
