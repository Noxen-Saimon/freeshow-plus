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
        _update("password", "stored", pwd)
        send("ACCESS", pwd)
    }
</script>

<div class="auth-page">
    <div class="panel">
        <div class="brand">
            <img class="logo" src={freeshowLogo} alt="FreeShow logo" draggable="false" />
            <div class="brand-text">
                <h1>FreeShow Remote</h1>
                <p class="subtitle">AMOLED Stage Console</p>
            </div>
        </div>

        <form on:submit|preventDefault={submit} class="auth-form">
            <div class="field-group">
                <label class="field-label" for="password-input">{translate("remote.password", $dictionary, "Password")}</label>
                <div class="field">
                    <span class="icon" aria-hidden="true">
                        <Icon id="locked" size={1.1} white />
                    </span>
                    <input id="password-input" class="input" type={showPassword ? "text" : "password"} name="password" autocomplete="current-password" placeholder={translate("remote.password", $dictionary, "Masukkan kata sandi")} on:input={(e) => _update("password", "stored", getValue(e))} on:change={(e) => _update("password", "stored", getValue(e))} value={$password.stored} />
                    <button type="button" class="toggle-vis" on:click={() => (showPassword = !showPassword)} aria-label={showPassword ? "Sembunyikan sandi" : "Tampilkan sandi"}>
                        {showPassword ? "Tutup" : "Lihat"}
                    </button>
                </div>
            </div>

            <button type="submit" class="submit-button" disabled={!$password.stored.trim()}>
                {translate("remote.submit", $dictionary, "Masuk")}
            </button>
        </form>
    </div>
</div>

<style>
    .auth-page {
        height: 100%;
        width: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: max(20px, env(safe-area-inset-top)) 20px max(20px, env(safe-area-inset-bottom));
        background: #000000;
        color: #f4f6fa;
    }

    .panel {
        width: min(420px, 100%);
        display: flex;
        flex-direction: column;
        gap: 24px;
        padding: 28px 24px;
        border-radius: 18px;
        background: #0b0e14;
        border: 1px solid #1f2735;
    }

    .brand {
        display: flex;
        gap: 14px;
        align-items: center;
    }

    .logo {
        width: 48px;
        height: 48px;
        object-fit: contain;
        flex-shrink: 0;
        display: block;
    }

    .brand-text {
        display: flex;
        flex-direction: column;
        gap: 2px;
        text-align: left;
    }

    h1 {
        margin: 0;
        padding: 0;
        font-size: 1.35rem;
        font-weight: 700;
        color: #f4f6fa;
        text-align: left;
        letter-spacing: -0.01em;
    }

    .subtitle {
        font-size: 0.82rem;
        color: #8b95a7;
        font-weight: 500;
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
        font-size: 0.86rem;
        font-weight: 600;
        color: #cbd5e1;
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
        opacity: 0.6;
        pointer-events: none;
    }

    .input {
        width: 100%;
        min-height: 52px;
        background: #000000;
        color: #f4f6fa;
        padding: 12px 68px 12px 44px;
        border: 1.5px solid #263042;
        border-radius: 12px;
        font-size: 1rem;
        font-family: inherit;
        transition: border-color 140ms ease;
    }

    .input:focus-visible {
        outline: none;
        border-color: #f59e0b;
        box-shadow: 0 0 0 3px rgba(245, 158, 11, 0.22);
    }

    .input::placeholder {
        color: #64748b;
    }

    .toggle-vis {
        position: absolute;
        right: 8px;
        min-height: 36px;
        padding: 0 10px;
        border: none;
        border-radius: 8px;
        background: transparent;
        color: #8b95a7;
        font-size: 0.8rem;
        font-weight: 600;
        cursor: pointer;
    }

    .toggle-vis:active {
        background: rgba(255, 255, 255, 0.08);
        color: #f4f6fa;
    }

    .submit-button {
        width: 100%;
        min-height: 52px;
        padding: 14px 18px;
        background: #f59e0b;
        color: #0a0c10;
        border: none;
        border-radius: 12px;
        font-family: inherit;
        font-size: 1rem;
        font-weight: 700;
        letter-spacing: 0.01em;
        cursor: pointer;
        transition:
            opacity 140ms ease,
            transform 100ms ease;
    }

    .submit-button:disabled {
        opacity: 0.35;
        cursor: not-allowed;
    }

    .submit-button:active:not(:disabled) {
        transform: scale(0.985);
    }

    .submit-button:focus-visible {
        outline: 2px solid #f59e0b;
        outline-offset: 2px;
    }
</style>
