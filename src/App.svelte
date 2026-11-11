<script lang="ts">
  import { onMount } from "svelte";
  import { asset } from "./lib/api";
  import { i18n } from "./lib/i18n/index.svelte";
  import { VALID_ROUTES, store } from "./lib/state/app.svelte";
  import type { RouteName } from "./lib/types";
  import Icon from "./lib/components/Icon.svelte";
  import AuthView from "./lib/components/AuthView.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Topbar from "./lib/components/Topbar.svelte";
  import Footer from "./lib/components/Footer.svelte";
  import DiscoverView from "./lib/components/DiscoverView.svelte";
  import CollectionView from "./lib/components/CollectionView.svelte";
  import TasteView from "./lib/components/TasteView.svelte";
  import HistoryView from "./lib/components/HistoryView.svelte";
  import SettingsView from "./lib/components/SettingsView.svelte";
  import DetailModal from "./lib/components/DetailModal.svelte";
  import InfoModal from "./lib/components/InfoModal.svelte";
  import ToastRegion from "./lib/components/ToastRegion.svelte";

  $effect(() => {
    if (store.bootStatus === "ready") {
      document.title = `${i18n.t(`routes.${store.route}`)} · Rezonance`;
    }
  });

  onMount(() => {
    void store.boot();

    const onHashChange = () => {
      const raw = location.hash.slice(1);
      const next: RouteName = (VALID_ROUTES as string[]).includes(raw)
        ? (raw as RouteName)
        : "discover";
      store.navigate(next);
    };

    const onAuthRequired = () => {
      store.forgetAccount();
    };

    const onBeforeUnload = (e: BeforeUnloadEvent) => {
      if (store.hasDraftChanges) {
        e.preventDefault();
        e.returnValue = "";
      }
    };

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && store.menuOpen) {
        store.menuOpen = false;
        store.applyDocumentSettings();
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k" && store.route === "discover") {
        e.preventDefault();
        document.querySelector<HTMLInputElement>("#query")?.focus();
      }
    };

    window.addEventListener("hashchange", onHashChange);
    window.addEventListener("auth-required", onAuthRequired);
    window.addEventListener("beforeunload", onBeforeUnload);
    document.addEventListener("keydown", onKeyDown);

    return () => {
      window.removeEventListener("hashchange", onHashChange);
      window.removeEventListener("auth-required", onAuthRequired);
      window.removeEventListener("beforeunload", onBeforeUnload);
      document.removeEventListener("keydown", onKeyDown);
    };
  });
</script>

<a
  class="skip-link"
  href="#main-content"
  onclick={(e) => {
    e.preventDefault();
    document.querySelector<HTMLElement>("#main-content")?.focus();
  }}
>
  {i18n.t("app.skipToContent")}
</a>

{#if store.bootStatus === "loading"}
  <div class="grid min-h-screen content-center justify-items-center gap-5 text-[0.857rem] text-[#8f7ea1]">
    <img class="mx-auto mb-5 block h-[84px] w-[84px] object-contain" src={asset("logo.png")} alt="Rezonance" />
    <p>{i18n.t("app.bootLoading")}</p>
  </div>
{:else if store.bootStatus === "error"}
  <div class="px-5 py-[70px] text-center">
    <img class="mx-auto mb-5 block h-[84px] w-[84px] object-contain" src={asset("logo.png")} alt="Rezonance" />
    <h1 class="text-[1.714rem]">{i18n.t("app.bootErrorTitle")}</h1>
    <p class="mx-auto mt-[15px] mb-[25px] max-w-[460px] text-[0.857rem] leading-[1.8] text-[#b594c7]">
      {store.bootError}
    </p>
    <button type="button" class="primary-button" onclick={() => store.boot()}>
      {i18n.t("app.retry")}
      <Icon name="refresh" class="h-4 w-4" />
    </button>
  </div>
{:else if store.bootStatus === "auth"}
  <AuthView />
{:else}
  <Sidebar />
  <main class="ml-[var(--sidebar)] min-h-screen">
    <Topbar />
    <div
      class="mx-auto max-w-[1530px] px-[38px] pt-[30px] pb-[26px] max-[1250px]:p-[26px] max-[1050px]:p-6 max-[800px]:px-[22px] max-[800px]:py-[25px] max-[560px]:px-4 max-[560px]:py-6"
      id="main-content"
      tabindex="-1"
    >
      {#if store.route === "discover"}
        <DiscoverView />
      {:else if store.route === "saved"}
        <CollectionView />
      {:else if store.route === "taste"}
        <TasteView />
      {:else if store.route === "history"}
        <HistoryView />
      {:else if store.route === "settings"}
        <SettingsView />
      {/if}
      <Footer />
    </div>
  </main>
{/if}

{#if store.modal.kind === "details"}
  <DetailModal id={store.modal.id} />
{:else if store.modal.kind === "info"}
  <InfoModal kind={store.modal.infoKind} />
{/if}

<ToastRegion />
