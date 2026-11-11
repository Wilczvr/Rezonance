<script lang="ts">
  import Icon from "./Icon.svelte";
  import { api, asset } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { AppLocale } from "../types";

  let mode = $state<"login" | "register">("login");
  let name = $state("");
  let email = $state("");
  let password = $state("");
  let confirm = $state("");
  let showPassword = $state(false);
  let submitting = $state(false);
  let error = $state("");

  let signup = $derived(mode === "register");

  $effect(() => {
    document.title = i18n.t(signup ? "auth.registerPageTitle" : "auth.loginPageTitle");
  });

  function switchMode(next: "login" | "register") {
    mode = next;
    error = "";
  }

  function changeLang(next: AppLocale) {
    i18n.setLocale(next);
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    error = "";
    if (signup && password !== confirm) {
      error = i18n.t("auth.passwordMismatch");
      return;
    }

    submitting = true;
    try {
      if (signup) {
        await api.register({ email, name, password });
      } else {
        await api.login({ email, password });
      }
      name = "";
      email = "";
      password = "";
      confirm = "";
      await store.boot();
    } catch (err) {
      error = i18n.formatError(err);
      submitting = false;
    }
  }
</script>

<main
  class="mx-auto grid min-h-screen max-w-[1320px] grid-cols-[1fr_minmax(0,490px)] items-center gap-[70px] px-14 py-12 max-[1200px]:grid-cols-[1fr_minmax(0,460px)] max-[1200px]:gap-[35px] max-[1200px]:p-[35px] max-[1000px]:max-w-[560px] max-[1000px]:grid-cols-1 max-[1000px]:px-[25px] max-[1000px]:py-[30px] max-[560px]:gap-[22px] max-[560px]:px-4 max-[560px]:py-5"
  id="main-content"
  tabindex="-1"
>
  <section class="self-center text-center" aria-label="Rezonance">
    <img
      src={asset("logo.png")}
      alt={i18n.t("app.title")}
      class="mx-auto mb-[25px] block w-[min(100%,280px)] max-[1000px]:mb-0 max-[1000px]:w-[140px] max-[560px]:w-[120px]"
    />
    <div class="max-[1000px]:hidden">
      <span class="mb-2 block text-[0.48rem] font-semibold leading-[1.8] tracking-[2px] text-[#81798f]">
        {i18n.t("auth.eyebrow")}
      </span>
      <h1 class="mt-3 text-[1.75rem] font-bold leading-[1.35] tracking-[-1.4px]">
        {i18n.t("auth.brandHeadlineLine1")}<br />{i18n.t("auth.brandHeadlineLine2")}
      </h1>
      <p class="mt-[18px] text-[0.72rem] leading-[1.9] text-[#a392b6]">
        {i18n.t("auth.brandSubtitleLine1")}<br />{i18n.t("auth.brandSubtitleLine2")}
      </p>
    </div>
  </section>

  <section
    class="min-w-0 rounded-[20px] border border-[#443153] bg-gradient-to-br from-[#24172e] to-[#14111d] p-[34px] shadow-[0_20px_70px_#0003] max-[1000px]:p-[30px] max-[560px]:px-5 max-[560px]:py-6"
  >
    <div class="mb-[17px] flex items-center justify-between gap-3">
      <div class="flex items-center gap-2 text-[0.48rem] font-bold tracking-[2px] text-[#b68dd8]">
        <img class="h-[26px] w-[26px] object-contain" src={asset("logo.png")} alt="" />
        REZONANCE
      </div>

      <div
        class="flex rounded-[7px] border border-[#3c2947] bg-[#110c17] p-[2px]"
        role="group"
        aria-label={i18n.t("auth.languageAria")}
      >
        <button
          type="button"
          class="rounded-[5px] px-2 py-1 text-[0.55rem] font-semibold transition-colors {i18n.locale ===
          'pl'
            ? 'bg-[#50325f] text-[#ebd9f7]'
            : 'text-[#95809f] hover:text-[#d1b6ef]'}"
          onclick={() => changeLang("pl")}
        >
          PL
        </button>
        <button
          type="button"
          class="rounded-[5px] px-2 py-1 text-[0.55rem] font-semibold transition-colors {i18n.locale ===
          'en'
            ? 'bg-[#50325f] text-[#ebd9f7]'
            : 'text-[#95809f] hover:text-[#d1b6ef]'}"
          onclick={() => changeLang("en")}
        >
          EN
        </button>
      </div>
    </div>

    <h2 class="text-[1.3rem] font-bold leading-[1.4] tracking-[-1px] max-[560px]:text-[1.15rem]">
      {i18n.t(signup ? "auth.registerTitle" : "auth.loginTitle")}
    </h2>
    <p class="mt-[9px] text-[0.68rem] leading-[1.8] text-[#aa92b9]">
      {i18n.t(signup ? "auth.registerLead" : "auth.loginLead")}
    </p>

    <div
      class="my-[23px] flex gap-[5px] rounded-[9px] border border-[#3c2947] bg-[#110c17] p-[5px]"
      role="group"
      aria-label={i18n.t("auth.tabsAria")}
    >
      <button
        type="button"
        aria-pressed={!signup}
        class="flex-1 rounded-[6px] p-[10px] text-[0.7rem] transition-colors {!signup
          ? 'bg-[#50325f] text-[#ebd9f7]'
          : 'text-[#95809f]'}"
        onclick={() => switchMode("login")}
      >
        {i18n.t("auth.loginTab")}
      </button>
      <button
        type="button"
        aria-pressed={signup}
        class="flex-1 rounded-[6px] p-[10px] text-[0.7rem] transition-colors {signup
          ? 'bg-[#50325f] text-[#ebd9f7]'
          : 'text-[#95809f]'}"
        onclick={() => switchMode("register")}
      >
        {i18n.t("auth.registerTab")}
      </button>
    </div>

    <form class="grid gap-[18px]" onsubmit={handleSubmit}>
      {#if signup}
        <div class="grid gap-2">
          <label for="auth-name" class="text-[0.68rem] text-[#cebadc]">
            {i18n.t("auth.nameLabel")}
          </label>
          <input
            id="auth-name"
            name="name"
            bind:value={name}
            autocomplete="nickname"
            maxlength="40"
            required
            placeholder={i18n.t("auth.namePlaceholder")}
            class="min-h-[49px] w-full rounded-[8px] border border-[#43304e] bg-[#120e19] px-[14px] py-3 text-[0.75rem] placeholder:text-[#776582]"
          />
        </div>
      {/if}

      <div class="grid gap-2">
        <label for="auth-email" class="text-[0.68rem] text-[#cebadc]">
          {i18n.t("auth.emailLabel")}
        </label>
        <input
          id="auth-email"
          name="email"
          type="email"
          bind:value={email}
          autocomplete="username"
          maxlength="254"
          required
          placeholder={i18n.t("auth.emailPlaceholder")}
          class="min-h-[49px] w-full rounded-[8px] border border-[#43304e] bg-[#120e19] px-[14px] py-3 text-[0.75rem] placeholder:text-[#776582]"
        />
      </div>

      <div class="grid gap-2">
        <label for="auth-password" class="text-[0.68rem] text-[#cebadc]">
          {i18n.t("auth.passwordLabel")}
        </label>
        <div class="relative">
          <input
            id="auth-password"
            name="password"
            type={showPassword ? "text" : "password"}
            bind:value={password}
            autocomplete={signup ? "new-password" : "current-password"}
            minlength={signup ? 12 : undefined}
            maxlength="128"
            required
            aria-describedby="password-hint"
            class="min-h-[49px] w-full rounded-[8px] border border-[#43304e] bg-[#120e19] py-3 pr-[45px] pl-[14px] text-[0.75rem]"
          />
          <button
            type="button"
            aria-label={i18n.t(showPassword ? "auth.passwordHide" : "auth.passwordShow")}
            aria-pressed={showPassword}
            class="absolute top-[7px] right-[7px] grid h-[35px] w-[35px] place-items-center text-[#9e85b3]"
            onclick={() => (showPassword = !showPassword)}
          >
            <Icon name="eye" class="h-[18px] w-[18px]" />
          </button>
        </div>
        <small id="password-hint" class="text-[0.57rem] leading-[1.8] text-[#967ca7]">
          {i18n.t(signup ? "auth.passwordHintRegister" : "auth.passwordHintLogin")}
        </small>
      </div>

      {#if signup}
        <div class="grid gap-2">
          <label for="auth-confirm" class="text-[0.68rem] text-[#cebadc]">
            {i18n.t("auth.confirmLabel")}
          </label>
          <input
            id="auth-confirm"
            name="confirm"
            type="password"
            bind:value={confirm}
            autocomplete="new-password"
            minlength="12"
            maxlength="128"
            required
            class="min-h-[49px] w-full rounded-[8px] border border-[#43304e] bg-[#120e19] px-[14px] py-3 text-[0.75rem]"
          />
        </div>
      {/if}

      {#if error}
        <p
          class="rounded-[7px] border border-[#80506b] bg-[#5d273b44] px-[13px] py-[11px] text-[0.7rem] leading-[1.8] text-[#f1b5cc]"
          role="alert"
        >
          {error}
        </p>
      {/if}

      <button type="submit" disabled={submitting} class="primary-button mt-1 min-h-[47px] w-full text-[0.75rem]">
        {#if submitting}
          {i18n.t(signup ? "auth.creatingAccount" : "auth.loggingIn")}
        {:else}
          {i18n.t(signup ? "auth.registerSubmit" : "auth.loginSubmit")}
          <Icon name="arrow" class="h-4 w-4" />
        {/if}
      </button>
    </form>

    <div class="mt-5 flex items-start gap-[10px] border-t border-[#392341] pt-5">
      <Icon name="bookmark" class="mt-[3px] h-4 w-4 text-[#ad89c8]" />
      <p class="text-[0.57rem] leading-[1.9] text-[#9c7daf]">
        {i18n.t("auth.footnote")}
      </p>
    </div>
  </section>
</main>
