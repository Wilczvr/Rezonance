<script lang="ts">
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";
</script>

<footer
  class="mt-[25px] flex flex-wrap items-center justify-between gap-[15px] border-t border-[#211b2a] pt-[18px] text-[0.571rem] leading-[1.8] text-[#5e536a] max-[560px]:items-start max-[560px]:text-[0.5rem]"
>
  <span>{i18n.t("app.footerCopyright", { year: new Date().getFullYear() })}</span>
  <div class="flex shrink-0 flex-wrap gap-4 max-[560px]:gap-[10px]">
    <button
      type="button"
      class="p-0 text-[0.571rem] text-[#7c6e88] hover:text-[#c9abdf] max-[560px]:text-[0.55rem]"
      onclick={() => store.openInfo("how")}
    >
      {i18n.t("app.howItWorks")}
    </button>
    <button
      type="button"
      class="p-0 text-[0.571rem] text-[#7c6e88] hover:text-[#c9abdf] max-[560px]:text-[0.55rem]"
      onclick={() => store.openInfo("about")}
    >
      {i18n.t("app.aboutApp")}
    </button>
  </div>
</footer>
