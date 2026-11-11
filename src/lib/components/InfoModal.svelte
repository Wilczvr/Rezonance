<script lang="ts">
  import Icon from "./Icon.svelte";
  import { i18n } from "../i18n/index.svelte";
  import { store } from "../state/app.svelte";

  interface Props {
    kind: "how" | "about";
  }

  let { kind }: Props = $props();
  let dialogEl = $state<HTMLDialogElement | null>(null);

  $effect(() => {
    if (dialogEl && !dialogEl.open) {
      dialogEl.showModal();
    }
  });

  function handleBackdropClick(e: MouseEvent) {
    if (!dialogEl || e.target !== dialogEl) return;
    const rect = dialogEl.getBoundingClientRect();
    if (
      e.clientX < rect.left ||
      e.clientX > rect.right ||
      e.clientY < rect.top ||
      e.clientY > rect.bottom
    ) {
      store.closeModal();
    }
  }
</script>

<dialog
  bind:this={dialogEl}
  class="rezonance-dialog"
  aria-labelledby="modal-title"
  onclick={handleBackdropClick}
  oncancel={(e) => {
    e.preventDefault();
    store.closeModal();
  }}
>
  <button
    type="button"
    class="icon-button sticky top-[14px] right-auto left-auto z-[5] mt-[14px] mr-[14px] -mb-[46px] ml-auto flex h-8 w-8 shrink-0 rounded-full border-[#7c5d8650] bg-[#17101ec9] text-[#e1cced]"
    aria-label={i18n.t("modal.closeAria")}
    onclick={() => store.closeModal()}
  >
    <Icon name="x" class="h-[17px] w-[17px]" />
  </button>

  <div class="p-8 max-[560px]:px-[22px] max-[560px]:py-7">
    <h2
      id="modal-title"
      class="mb-[13px] text-[1.643rem] tracking-[-0.7px] max-[560px]:text-[1.25rem]"
    >
      {i18n.t(kind === "about" ? "modal.aboutTitle" : "modal.howTitle")}
    </h2>
    <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#b295c4] max-[560px]:text-[0.74rem]">
      {i18n.t("modal.infoBody1")}
    </p>
    <p class="mb-5 text-[0.785rem] leading-[1.9] text-[#b295c4] max-[560px]:text-[0.74rem]">
      {i18n.t("modal.infoBody2")}
    </p>
    <div class="mt-6 flex justify-end gap-[9px]">
      <button type="button" class="primary-button" onclick={() => store.closeModal()}>
        {i18n.t("modal.infoConfirm")}
        <Icon name="check" class="h-4 w-4" />
      </button>
    </div>
  </div>
</dialog>
