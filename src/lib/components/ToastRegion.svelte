<script lang="ts">
  import Icon from "./Icon.svelte";
  import { store } from "../state/app.svelte";
</script>

<div
  id="toast-region"
  class="fixed right-[25px] bottom-[25px] z-[100] grid max-w-[min(370px,calc(100vw-30px))] gap-2 max-[560px]:right-[15px] max-[560px]:bottom-[18px]"
  role="status"
  aria-live="polite"
>
  {#each store.toasts as toast (toast.id)}
    <div
      class="toast-enter flex items-center gap-[10px] rounded-[10px] border bg-[#2b1b37f5] px-4 py-[13px] text-[0.785rem] leading-[1.8] shadow-[0_8px_30px_#0008] max-[560px]:text-[0.7rem] {toast.error
        ? 'border-[#9a526d] text-[#eeb5c8]'
        : 'border-[#77538e] text-[#e3cdef]'}"
    >
      <Icon name={toast.error ? "info" : "check"} class="h-4 w-4 text-[#ba99db]" />
      <span>{toast.message}</span>
    </div>
  {/each}
</div>
