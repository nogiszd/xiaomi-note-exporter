<script setup lang="ts">
import { getVersion } from "@tauri-apps/api/app";

import logo from "@/assets/logo.png";
import PenIcon from "@/components/pen-icon.vue";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Separator } from "@/components/ui/separator";

defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (event: "update:open", value: boolean): void;
}>();

// changing the key restarts the header animation
const playCount = ref(0);

const appName = "Xiaomi Note Exporter";
const appVersion = ref("");
const appLicense = "GNU General Public License v3.0 (GPL-3.0)";

onMounted(async () => {
  appVersion.value = await getVersion();
});

const libraries = [
  { name: "Tauri", license: "MIT" },
  { name: "Vue 3", license: "MIT" },
  { name: "Vite", license: "MIT" },
  { name: "Tailwind CSS", license: "MIT" },
  { name: "shadcn-vue", license: "MIT" },
  { name: "Pinia", license: "MIT" },
  { name: "Vue Router", license: "MIT" },
  { name: "md-editor-v3", license: "MIT" },
  { name: "rusqlite", license: "MIT" },
  { name: "reqwest", license: "MIT" },
  { name: "chrono", license: "MIT" },
] as const;

const fonts = [
  { name: "Onest", license: "OFL 1.1" },
  { name: "Bricolage Grotesque", license: "OFL 1.1" },
] as const;

function onOpenChange(value: boolean) {
  emit("update:open", value);
}

// focus the popup itself instead of the logo button
function onOpenAutoFocus(event: Event) {
  event.preventDefault();
  (event.target as HTMLElement).focus();
}
</script>

<template>
  <Dialog :open="open" @update:open="onOpenChange">
    <DialogContent
      :show-close-button="false"
      class="gap-6 overflow-hidden pt-0 outline-none sm:max-w-lg"
      @open-auto-focus="onOpenAutoFocus"
    >
      <DialogHeader
        class="relative -mx-6 flex-row items-center gap-4 overflow-hidden bg-paper p-6 pb-14 text-left text-paper-ink"
      >
        <div
          :key="playCount"
          class="pointer-events-none absolute inset-0"
          aria-hidden="true"
        >
          <div
            class="absolute inset-x-0 bottom-3 h-6 border-b-3 border-paper-rule"
          >
            <div class="about-ink handwriting h-full w-full bg-paper-ink" />
            <PenIcon class="about-pen absolute bottom-0.5 left-full size-14" />
          </div>
          <div class="about-sheen absolute inset-y-0 left-0 w-1/3" />
        </div>
        <button
          type="button"
          aria-label="Replay animation"
          class="about-logo-button relative shrink-0 cursor-pointer rounded-2xl outline-none focus-visible:ring-3 focus-visible:ring-paper-ink"
          @click="playCount += 1"
        >
          <img
            :key="playCount"
            :src="logo"
            alt=""
            draggable="false"
            class="about-logo size-16 rounded-2xl border-2 border-[#fffaf0]"
          />
        </button>
        <div class="relative">
          <DialogTitle
            class="font-display text-2xl leading-tight tracking-tight"
            >{{ appName }}</DialogTitle
          >
          <DialogDescription class="text-paper-ink"
            >Version {{ appVersion }}</DialogDescription
          >
        </div>
      </DialogHeader>

      <p class="text-sm">
        License: <span class="text-muted-foreground">{{ appLicense }}</span>
      </p>

      <div class="grid gap-2 text-sm">
        <h3 class="font-medium">Libraries</h3>
        <ul class="grid grid-cols-2 gap-x-8 gap-y-1.5 text-muted-foreground">
          <li
            v-for="library in libraries"
            :key="library.name"
            class="flex justify-between gap-3"
          >
            <span class="text-foreground">{{ library.name }}</span>
            <span>{{ library.license }}</span>
          </li>
        </ul>
      </div>

      <Separator />

      <div class="grid gap-2 text-sm">
        <h3 class="font-medium">Fonts</h3>
        <ul class="grid grid-cols-2 gap-x-8 gap-y-1.5 text-muted-foreground">
          <li
            v-for="font in fonts"
            :key="font.name"
            class="flex justify-between gap-3"
          >
            <span class="text-foreground">{{ font.name }}</span>
            <span>{{ font.license }}</span>
          </li>
        </ul>
      </div>

      <DialogFooter>
        <DialogClose as-child>
          <Button variant="outline">Close</Button>
        </DialogClose>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style scoped>
.about-sheen {
  background: linear-gradient(
    90deg,
    transparent,
    rgb(255 250 240 / 0.22),
    transparent
  );
  transform: translateX(-150%) skewX(-20deg);
}

@media (prefers-reduced-motion: no-preference) {
  .about-ink {
    animation: about-ink 1.8s 0.2s ease-in-out backwards;
  }

  .about-pen {
    animation:
      about-pen 1.8s 0.2s ease-in-out backwards,
      about-scribble 0.15s ease-in-out 14 alternate;
  }

  .about-logo,
  .about-logo-button:hover {
    animation: about-logo 0.6s ease-out;
  }

  .about-sheen {
    animation: about-sheen 5s 1.9s ease-in-out infinite;
  }
}

@keyframes about-ink {
  from {
    clip-path: inset(0 100% 0 0);
  }
  to {
    clip-path: inset(0);
  }
}

@keyframes about-pen {
  from {
    left: 0;
  }
}

@keyframes about-scribble {
  to {
    transform: translateY(-6px) rotate(-3deg);
  }
}

@keyframes about-logo {
  30% {
    transform: rotate(-8deg) scale(1.06);
  }
  65% {
    transform: rotate(5deg);
  }
}

/* sweeps across, then rests until the next round */
@keyframes about-sheen {
  25%,
  to {
    transform: translateX(400%) skewX(-20deg);
  }
}
</style>
