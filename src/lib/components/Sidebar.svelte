<script lang="ts">
  import Icon from "./Icon.svelte";
  import { asset } from "../api";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
  import type { MediaType, RouteName } from "../types";

  let isMobile = $state(false);
  let sidebarEl = $state<HTMLElement | null>(null);

  const spaceLinks: Array<{ route: RouteName; icon: string }> = [
    { route: "discover", icon: "compass" },
    { route: "saved", icon: "bookmark" },
    { route: "taste", icon: "sliders" },
    { route: "history", icon: "clock" },
  ];

  const libraryCategories: Array<{ type: MediaType; icon: string }> = [
    { type: "movies", icon: "film" },
    { type: "series", icon: "tv" },
    { type: "music", icon: "music" },
  ];

  $effect(() => {
    const sync = () => {
      isMobile = window.innerWidth <= 800;
    };
    sync();
    window.addEventListener("resize", sync);
    return () => window.removeEventListener("resize", sync);
  });

  $effect(() => {
    if (sidebarEl) {
      sidebarEl.inert = isMobile && !store.menuOpen;
    }
  });

  async function selectLibrary(type: MediaType) {
    if (store.busy) return;
    store.type = type;
    store.filters = {};
    store.go("discover");
    await store.generate();
  }
</script>

{#if store.menuOpen}
  <button
    type="button"
    class="fixed inset-0 z-[34] hidden bg-[#0009] backdrop-blur-[3px] max-[800px]:block"
    aria-label={i18n.t("modal.closeAria")}
    onclick={() => {
      store.menuOpen = false;
      store.applyDocumentSettings();
    }}
  ></button>
{/if}

<aside
  bind:this={sidebarEl}
  class="fixed inset-y-0 left-0 z-[35] flex w-[var(--sidebar)] flex-col overflow-y-auto border-r border-[#22222e] bg-[var(--color-sidebar)] px-[18px] pt-[30px] pb-[18px] transition-transform duration-200 max-[800px]:w-[270px] {store.menuOpen
    ? 'max-[800px]:translate-x-0'
    : 'max-[800px]:-translate-x-full'}"
  aria-label={i18n.t("nav.mainNavAria")}
>
  <a
    href="#discover"
    class="mb-[27px] flex cursor-pointer items-center gap-[10px] px-[10px] max-[1000px]:gap-[5px] max-[1000px]:px-0 max-[800px]:gap-[10px] max-[800px]:px-[10px]"
    aria-label={i18n.t("nav.brandHomeAria")}
  >
    <span class="relative h-[38px] w-[38px] shrink-0 overflow-hidden rounded-[8px] max-[1000px]:w-[35px] max-[800px]:w-[38px]">
      <img src={asset("logo.png")} alt="" class="h-full w-full object-contain" />
    </span>
    <span>
      <span class="block text-[1.2rem] font-bold tracking-[-0.9px] max-[1000px]:text-[1rem] max-[800px]:text-[1.2rem]">
        Rez<span class="text-[#b59af5]">o</span>nance
      </span>
      <span class="mt-1 block text-[0.38rem] tracking-[1px] text-[#8e8a9e]">
        {i18n.t("app.tagline")}
      </span>
    </span>
  </a>

  <div class="mb-3 px-4 text-[0.53rem] font-bold tracking-[1.7px] text-[#6e6b7d] max-[800px]:text-[0.55rem]">
    {i18n.t("nav.yourSpace")}
  </div>

  <nav class="grid gap-[6px]">
    {#each spaceLinks as link (link.route)}
      {@const active = store.route === link.route}
      <a
        href={`#${link.route}`}
        aria-current={active ? "page" : undefined}
        class="relative flex items-center gap-3 rounded-[9px] px-[14px] py-3 text-left text-[0.857rem] font-semibold leading-[1.5] transition-colors {active
          ? 'nav-link-active'
          : 'text-[#9995ab] hover:bg-[#1c1927] hover:text-[#e8defb]'}"
      >
        <Icon name={link.icon} class="h-[18px] w-[18px]" />
        <span>{i18n.t(`routes.${link.route}`)}</span>
        {#if link.route === "saved"}
          <span class="ml-auto rounded-[5px] bg-[#ffffff0a] px-[6px] py-[1px] text-[0.714rem] text-[#a9a4bc]">
            {store.profile?.saved.length ?? 0}
          </span>
        {/if}
      </a>
    {/each}
  </nav>

  <div class="mx-[14px] my-[17px] h-[1px] bg-[#23212f]"></div>

  <div class="mb-3 px-4 text-[0.53rem] font-bold tracking-[1.7px] text-[#6e6b7d] max-[800px]:text-[0.55rem]">
    {i18n.t("nav.library")}
  </div>

  <nav class="grid gap-[6px]">
    {#each libraryCategories as cat (cat.type)}
      <button
        type="button"
        class="relative flex items-center gap-3 rounded-[9px] px-[14px] py-3 text-left text-[0.857rem] font-semibold leading-[1.5] text-[#9995ab] transition-colors hover:bg-[#1c1927] hover:text-[#e8defb]"
        onclick={() => selectLibrary(cat.type)}
      >
        <Icon name={cat.icon} class="h-[18px] w-[18px]" />
        <span>{i18n.t(`categories.${cat.type}`)}</span>
      </button>
    {/each}
  </nav>

  <div class="mt-auto min-h-0 pt-6 max-[850px]:pt-[18px]">
    <div
      class="mx-[5px] mb-5 rounded-[12px] border border-[#3a2a51] bg-[radial-gradient(at_100%_0,#6d379d24,transparent_75%),#171321] px-[14px] py-4 max-[850px]:hidden"
    >
      <div class="mb-2 flex items-center gap-[6px] text-[0.785rem] font-bold text-[#c8b1f6]">
        <Icon name="wave" class="h-[17px] w-[17px]" />
        {i18n.t("nav.tastePromoTitle")}
      </div>
      <p class="text-[0.785rem] leading-[1.8] text-[#91869e]">
        {i18n.t("nav.tastePromoBodyLine1")}<br />{i18n.t("nav.tastePromoBodyLine2")}
      </p>
      <button
        type="button"
        class="mt-3 flex items-center gap-5 text-[0.714rem] font-bold text-[#c8b1f6]"
        onclick={() => store.go("taste")}
      >
        {i18n.t("nav.tastePromoAction")}
        <Icon name="arrow" class="h-[14px] w-[14px]" />
      </button>
    </div>

    <a
      href="#settings"
      aria-current={store.route === "settings" ? "page" : undefined}
      class="relative flex items-center gap-3 rounded-[9px] px-[14px] py-3 text-left text-[0.857rem] font-semibold leading-[1.5] transition-colors {store.route ===
      'settings'
        ? 'nav-link-active'
        : 'text-[#9995ab] hover:bg-[#1c1927] hover:text-[#e8defb]'}"
    >
      <Icon name="settings" class="h-[18px] w-[18px]" />
      <span>{i18n.t("routes.settings")}</span>
    </a>

    <button
      type="button"
      class="mt-1 flex w-full items-center gap-[10px] border-t border-[#24212f] px-2 pt-[17px] text-left leading-[1.5]"
      onclick={() => store.go("settings")}
    >
      <span
        class="grid h-[34px] w-[34px] shrink-0 place-items-center rounded-full border border-[#7b57975c] bg-gradient-to-br from-[#6a4c94] to-[#29203c] text-[0.857rem] font-bold text-[#e0cbff]"
      >
        {(store.profile?.name.charAt(0) || "?").toUpperCase()}
      </span>
      <span class="min-w-0">
        <span class="block overflow-wrap-anywhere text-[0.68rem] font-bold">
          {store.profile?.name ?? ""}
        </span>
        <span class="mt-[3px] block text-[0.55rem] text-[#777184]">
          {i18n.t("nav.profileCaption")}
        </span>
      </span>
      <Icon name="down" class="ml-auto h-[15px] w-[15px] text-[#7d748e]" />
    </button>
  </div>
</aside>
