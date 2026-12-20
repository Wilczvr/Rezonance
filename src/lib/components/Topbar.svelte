<script lang="ts">
  import Icon from "./Icon.svelte";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
</script>

<header
  class="flex min-h-[78px] items-center justify-between border-b border-[#21202c] bg-[var(--color-topbar)] px-[38px] py-[15px] max-[1250px]:px-[26px] max-[800px]:min-h-[65px] max-[800px]:px-[22px] max-[560px]:px-[17px]"
>
  <div
    class="flex items-center gap-[11px] text-[0.785rem] text-[#676174] max-[1000px]:text-[0.6rem] max-[800px]:gap-[9px]"
  >
    <button
      type="button"
      class="icon-button hidden max-[800px]:inline-flex"
      aria-label={i18n.t("nav.openMenu")}
      onclick={() => {
        store.menuOpen = !store.menuOpen;
        store.applyDocumentSettings();
      }}
    >
      <Icon name="menu" class="h-[17px] w-[17px]" />
    </button>
    <span class="max-[800px]:hidden">{i18n.t("nav.breadcrumbsRoot")}</span>
    <Icon name="chevron" class="h-3 w-3" />
    <strong class="font-medium text-[#d5d0df] max-[560px]:font-semibold">
      {i18n.t(`routes.${store.route}`)}
    </strong>
  </div>

  <div class="flex items-center gap-[19px] max-[1050px]:gap-3 max-[800px]:gap-[13px]">
    <span class="flex items-center gap-2 text-[0.65rem] text-[#b1a6c3] max-[800px]:text-[0.6rem]">
      <Icon name="user" class="h-[17px] w-[17px]" />
      {store.profile?.name || i18n.t("nav.myAccount")}
    </span>
    <span class="h-[21px] w-[1px] bg-[#2a2635] max-[800px]:hidden"></span>
    <button
      type="button"
      class="icon-button max-[560px]:hidden"
      aria-label={i18n.t("nav.howTitle")}
      onclick={() => store.openInfo("how")}
    >
      <Icon name="info" class="h-[17px] w-[17px]" />
    </button>
    <button
      type="button"
      class="grid h-[34px] w-[34px] place-items-center rounded-full border border-[#7b57975c] bg-gradient-to-br from-[#6a4c94] to-[#29203c] text-[0.857rem] font-bold text-[#e0cbff]"
      aria-label={i18n.t("nav.openProfile")}
      onclick={() => store.go("settings")}
    >
      {(store.profile?.name.charAt(0) || "?").toUpperCase()}
    </button>
  </div>
</header>
