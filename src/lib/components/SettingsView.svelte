<script lang="ts">
  import Icon from "./Icon.svelte";
  import { api, asset } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { AppLocale } from "../types";

  let profileName = $state(store.profile?.name ?? "");
  let sliderPct = $state(Math.round((store.profile?.settings.fontScale ?? 1.5) * 100));
  let anilistUsername = $state("");
  let importingAnilist = $state(false);

  $effect(() => {
    if (store.profile) {
      profileName = store.profile.name;
      sliderPct = Math.round((store.profile.settings.fontScale ?? 1.5) * 100);
    }
  });

  const interfaceToggles: Array<{
    key: "compact" | "animations" | "hideSeen";
    titleKey: string;
    descKey: string;
  }> = [
    { key: "compact", titleKey: "settings.compactTitle", descKey: "settings.compactDesc" },
    {
      key: "animations",
      titleKey: "settings.animationsTitle",
      descKey: "settings.animationsDesc",
    },
    { key: "hideSeen", titleKey: "settings.hideSeenTitle", descKey: "settings.hideSeenDesc" },
  ];

  async function saveName(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = profileName.trim();
    if (!trimmed) return;
    await store.updateProfile({ name: trimmed }, "settings.toastNameSaved");
  }

  function handleFontInput(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    sliderPct = val;
    store.fontScalePreview = val / 100;
    store.applyDocumentSettings();
  }

  async function handleFontChange(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    const ok = await store.updateProfile(
      { settings: { fontScale: val / 100 } },
      "settings.toastFontSaved",
    );
    if (!ok && store.profile) {
      sliderPct = Math.round(store.profile.settings.fontScale * 100);
    }
  }

  async function resetFontScale() {
    sliderPct = 150;
    await store.updateProfile({ settings: { fontScale: 1.5 } }, "settings.toastFontReset");
  }

  async function toggleSetting(key: "compact" | "animations" | "hideSeen") {
    if (!store.profile) return;
    await store.updateProfile(
      { settings: { [key]: !store.profile.settings[key] } },
      "settings.toastSettingSaved",
    );
  }

  async function changeLanguage(lang: AppLocale) {
    await store.setLanguage(lang);
  }

  async function exportData() {
    try {
      const json = await api.export();
      const url = URL.createObjectURL(
        new Blob([JSON.stringify(json, null, 2)], { type: "application/json" }),
      );
      const a = document.createElement("a");
      a.href = url;
      a.download = "rezonance-moj-profil.json";
      document.body.append(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 5000);
      store.toast(i18n.t("settings.toastExported"));
    } catch (err) {
      store.toast(i18n.formatError(err), true);
    }
  }

  async function importFromAnilist(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = anilistUsername.trim();
    if (!trimmed || importingAnilist) return;
    importingAnilist = true;
    try {
      const res = await store.importAnilist(trimmed);
      store.toast(
        i18n.t("settings.toastAnilistImported", {
          count: res.importedCount,
          rated: res.ratedCount,
        }),
      );
      anilistUsername = "";
    } catch (err) {
      store.toast(i18n.formatError(err), true);
    } finally {
      importingAnilist = false;
    }
  }
</script>

<section class="mb-7">
  <div class="mb-2 text-[0.643rem] font-semibold tracking-[2px] text-[#81798f]">
    {i18n.t("settings.eyebrow")}
  </div>
  <h1 class="text-[2rem] font-bold tracking-[-1px] max-[560px]:text-[1.5rem]">
    {i18n.t("settings.title")}
  </h1>
  <p class="mt-[10px] text-[0.857rem] leading-[1.9] text-[#9988a8] max-[560px]:text-[0.74rem]">
    {i18n.t("settings.subtitle")}
  </p>
</section>

<div class="grid grid-cols-[minmax(0,1.6fr)_minmax(0,0.85fr)] items-start gap-[22px] max-[1200px]:grid-cols-1">
  <div>
    <section class="panel-surface min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="user" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("settings.accountTitle")}
      </h2>

      <form class="mt-4 flex flex-wrap items-end gap-[10px]" onsubmit={saveName}>
        <div class="grid min-w-[180px] flex-1 gap-[7px]">
          <label for="profile-name" class="text-[0.714rem] text-[#9c90ad]">
            {i18n.t("settings.profileNameLabel")}
          </label>
          <input
            id="profile-name"
            bind:value={profileName}
            maxlength="40"
            required
            class="w-full rounded-[7px] p-[11px] text-[0.857rem]"
          />
        </div>
        <button
          class="primary-button max-[560px]:p-3 max-[560px]:text-[0.714rem]"
          type="submit"
        >
          {i18n.t("settings.saveButton")}
        </button>
      </form>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="sliders" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("settings.readabilityTitle")}
      </h2>
      <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#95809f] max-[560px]:text-[0.7rem]">
        {i18n.t("settings.readabilityDesc")}
      </p>

      <div class="py-[6px]">
        <label
          for="font-scale"
          class="flex items-center justify-between gap-5 text-[0.78rem] text-[#cdb3de]"
        >
          {i18n.t("settings.fontSizeLabel")}
          <output
            for="font-scale"
            class="rounded-[7px] border border-[#6f4985] bg-[#41264f] px-[10px] py-[5px] font-bold text-[#e5c4ff]"
          >
            {sliderPct}%
          </output>
        </label>
        <input
          id="font-scale"
          type="range"
          min="100"
          max="200"
          step="5"
          value={sliderPct}
          aria-describedby="font-scale-help"
          class="mt-[22px] mb-[10px] h-5 w-full cursor-pointer border-0 bg-transparent p-0 accent-[#b47ee1] shadow-none"
          oninput={handleFontInput}
          onchange={handleFontChange}
        />
        <div class="flex justify-between gap-2 text-[0.55rem] text-[#9878ab] max-[560px]:text-[0.52rem]">
          <span>100%</span>
          <span>{i18n.t("settings.defaultBadge")}</span>
          <span>200%</span>
        </div>
        <p id="font-scale-help" class="py-[17px] text-[0.85rem] leading-[1.9] text-[#d7bfe7] max-[560px]:text-[0.8rem]">
          {i18n.t("settings.fontPreview")}
        </p>
        <button
          type="button"
          class="py-1 text-[0.65rem] text-[#bca1e1] hover:text-[#eddaff]"
          onclick={resetFontScale}
        >
          {i18n.t("settings.fontReset")}
        </button>
      </div>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="sliders" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("settings.interfaceTitle")}
      </h2>

      {#each interfaceToggles as toggle (toggle.key)}
        {@const checked = store.profile?.settings[toggle.key] ?? false}
        <div
          class="flex items-center justify-between gap-5 border-b border-[#302039] py-[18px] last:border-b-0 max-[560px]:items-start max-[560px]:gap-[14px]"
        >
          <div class="min-w-0">
            <h3 class="text-[0.857rem] font-semibold max-[560px]:text-[0.8rem]">
              {i18n.t(toggle.titleKey)}
            </h3>
            <p class="mt-[5px] text-[0.785rem] leading-[1.85] text-[#957ca3] max-[560px]:text-[0.68rem]">
              {i18n.t(toggle.descKey)}
            </p>
          </div>
          <button
            type="button"
            class="switch-track ml-auto {checked ? 'active' : ''}"
            role="switch"
            aria-checked={checked}
            aria-label={i18n.t(toggle.titleKey)}
            onclick={() => toggleSetting(toggle.key)}
          ></button>
        </div>
      {/each}

      <div
        class="flex flex-wrap items-center justify-between gap-5 border-t border-[#302039] py-[18px]"
      >
        <div class="min-w-0">
          <h3 class="text-[0.857rem] font-semibold max-[560px]:text-[0.8rem]">
            {i18n.t("settings.languageTitle")}
          </h3>
          <p class="mt-[5px] text-[0.785rem] leading-[1.85] text-[#957ca3] max-[560px]:text-[0.68rem]">
            {i18n.t("settings.languageDesc")}
          </p>
        </div>
        <div class="flex gap-1 rounded-[7px] border border-[#3c2947] bg-[#110c17] p-[3px]">
          <button
            type="button"
            class="rounded-[5px] px-3 py-[6px] text-[0.68rem] font-semibold {i18n.locale === 'pl'
              ? 'bg-[#50325f] text-[#ebd9f7]'
              : 'text-[#95809f] hover:text-[#d1b6ef]'}"
            onclick={() => changeLanguage("pl")}
          >
            {i18n.t("settings.languagePl")}
          </button>
          <button
            type="button"
            class="rounded-[5px] px-3 py-[6px] text-[0.68rem] font-semibold {i18n.locale === 'en'
              ? 'bg-[#50325f] text-[#ebd9f7]'
              : 'text-[#95809f] hover:text-[#d1b6ef]'}"
            onclick={() => changeLanguage("en")}
          >
            {i18n.t("settings.languageEn")}
          </button>
        </div>
      </div>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px] max-[560px]:px-[18px] max-[560px]:py-[22px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6] max-[560px]:text-[0.95rem]">
        <Icon name="download" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("settings.dataTitle")}
      </h2>

      <div class="flex flex-wrap items-center justify-between gap-5 border-b border-[#302039] py-[18px]">
        <div class="min-w-0">
          <h3 class="text-[0.857rem] font-semibold max-[560px]:text-[0.8rem]">
            {i18n.t("settings.anilistTitle")}
          </h3>
          <p class="mt-[5px] text-[0.785rem] leading-[1.85] text-[#957ca3] max-[560px]:text-[0.68rem]">
            {i18n.t("settings.anilistDesc")}
          </p>
        </div>
        <form class="flex flex-wrap items-center gap-[10px]" onsubmit={importFromAnilist}>
          <input
            type="text"
            bind:value={anilistUsername}
            maxlength="64"
            required
            placeholder={i18n.t("settings.anilistPlaceholder")}
            class="w-[180px] rounded-[7px] p-[10px] text-[0.8rem]"
          />
          <button type="submit" class="secondary-button" disabled={importingAnilist}>
            {i18n.t(importingAnilist ? "settings.anilistImporting" : "settings.anilistButton")}
          </button>
        </form>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-5 py-[18px]">
        <div class="min-w-0">
          <h3 class="text-[0.857rem] font-semibold max-[560px]:text-[0.8rem]">
            {i18n.t("settings.exportTitle")}
          </h3>
          <p class="mt-[5px] text-[0.785rem] leading-[1.85] text-[#957ca3] max-[560px]:text-[0.68rem]">
            {i18n.t("settings.exportDesc")}
          </p>
        </div>
        <button type="button" class="secondary-button" onclick={exportData}>
          <Icon name="download" class="h-[14px] w-[14px]" />
          {i18n.t("settings.exportButton")}
        </button>
      </div>
    </section>
  </div>

  <aside class="max-[1200px]:hidden">
    <section class="panel-surface min-w-0 p-[23px]">
      <img
        class="mx-auto mb-5 block w-[min(100%,160px)]"
        src={asset("logo.png")}
        alt={i18n.t("app.title")}
      />
      <div class="text-[0.785rem] leading-[1.9] text-[#aa8fba]">
        <strong class="text-[#d4b5e4]">{i18n.t("settings.aboutTagline")}</strong>
        <br />
        {i18n.t("settings.aboutDesc")}
      </div>
      <div class="mt-[17px] flex items-center gap-[7px] text-[0.643rem] text-[#9378a4]">
        <span class="h-[5px] w-[5px] rounded-full bg-[#ac8be6] shadow-[0_0_8px_#ac8be652]"></span>
        {i18n.t("settings.aboutBrandName")}
      </div>
    </section>

    <section class="panel-surface mt-5 min-w-0 p-[23px]">
      <h2 class="mb-[9px] flex items-center gap-[9px] text-[1rem] leading-[1.6]">
        <Icon name="bookmark" class="h-[17px] w-[17px] text-[#ac84cc]" />
        {i18n.t("settings.spaceTitle")}
      </h2>
      <p class="text-[0.785rem] leading-[1.9] text-[#aa8fba]">
        {i18n.t("settings.spaceDesc")}
      </p>
    </section>
  </aside>
</div>
