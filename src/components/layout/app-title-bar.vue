<script setup lang="ts">
import { Copy, Minus, Square, X } from "@lucide/vue";
import { getCurrentWindow } from "@tauri-apps/api/window";

const visible = ref(false);
const isMaximized = ref(false);
let stopResizeListener: (() => void) | undefined;

const buttonClass =
  "grid h-9 w-11.5 place-items-center text-sidebar-foreground outline-none hover:bg-sidebar-accent focus-visible:ring-2 focus-visible:ring-sidebar-ring focus-visible:ring-inset";

async function updateMaximized() {
  isMaximized.value = await getCurrentWindow().isMaximized();
}

onMounted(async () => {
  try {
    // only needed where the native title bar is turned off
    if (await getCurrentWindow().isDecorated()) {
      return;
    }
    visible.value = true;
    await updateMaximized();
    stopResizeListener = await getCurrentWindow().onResized(() => {
      void updateMaximized();
    });
  } catch {
    // not running inside Tauri
  }
});

onUnmounted(() => stopResizeListener?.());
</script>

<template>
  <div
    v-if="visible"
    data-tauri-drag-region
    class="pointer-events-auto relative z-60 flex h-9 shrink-0 justify-end select-none"
  >
    <button
      type="button"
      aria-label="Minimize"
      :class="buttonClass"
      @click="getCurrentWindow().minimize()"
    >
      <Minus class="size-4" />
    </button>
    <button
      type="button"
      :aria-label="isMaximized ? 'Restore' : 'Maximize'"
      :class="buttonClass"
      @click="getCurrentWindow().toggleMaximize()"
    >
      <Copy v-if="isMaximized" class="size-3.5 -scale-x-100" />
      <Square v-else class="size-3.5" />
    </button>
    <button
      type="button"
      aria-label="Close"
      :class="[buttonClass, 'hover:bg-[#c42b1c] hover:text-white']"
      @click="getCurrentWindow().close()"
    >
      <X class="size-4" />
    </button>
  </div>
  <div v-else class="h-2 shrink-0" />
</template>
