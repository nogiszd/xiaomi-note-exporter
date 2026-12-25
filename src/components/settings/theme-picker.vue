<script setup lang="ts">
import type { AppSettings } from "@/types";

type Theme = AppSettings["theme"];

const settingsStore = useSettingsStore();

const light = { desk: "#e3e8f0", sheet: "#fcfdff", line: "#c3cbd9" };
const dark = { desk: "#10141d", sheet: "#1a202c", line: "#465066" };

const options: { value: Theme; label: string; previews: (typeof light)[] }[] = [
  { value: "light", label: "Light", previews: [light] },
  { value: "dark", label: "Dark", previews: [dark] },
  { value: "system", label: "System", previews: [light, dark] },
];

async function selectTheme(theme: Theme) {
  try {
    await settingsStore.save({ ...settingsStore.settings, theme });
  } catch {
    // the store keeps the message and the form shows it
  }
}
</script>

<template>
  <div
    role="radiogroup"
    aria-label="Theme"
    class="flex flex-wrap gap-4 lg:justify-end lg:pr-1"
  >
    <label
      v-for="option in options"
      :key="option.value"
      class="group grid cursor-pointer gap-2 text-sm"
    >
      <input
        type="radio"
        name="theme"
        class="peer sr-only"
        :value="option.value"
        :checked="settingsStore.settings.theme === option.value"
        @change="selectTheme(option.value)"
      />
      <span
        class="relative block h-20 w-32 overflow-hidden rounded-lg ring-1 ring-input ring-offset-2 ring-offset-background peer-checked:ring-2 peer-checked:ring-ring peer-focus-visible:outline-2 peer-focus-visible:outline-offset-4 peer-focus-visible:outline-ring"
        aria-hidden="true"
      >
        <span
          v-for="(preview, index) in option.previews"
          :key="preview.desk"
          class="absolute inset-0 flex gap-1.5 p-1.5"
          :style="{
            background: preview.desk,
            clipPath: index > 0 ? 'inset(0 0 0 50%)' : undefined,
          }"
        >
          <span class="grid w-6 content-start gap-1 pt-1">
            <span
              v-for="n in 3"
              :key="n"
              class="h-1 rounded-full"
              :style="{ background: preview.line }"
            />
          </span>
          <span
            class="grid flex-1 content-start gap-1.5 rounded-md p-1.5"
            :style="{ background: preview.sheet }"
          >
            <span class="h-5 rounded-sm bg-paper" />
            <span
              class="h-1 rounded-full"
              :style="{ background: preview.line }"
            />
            <span
              class="h-1 w-2/3 rounded-full"
              :style="{ background: preview.line }"
            />
          </span>
        </span>
      </span>
      <span
        class="text-muted-foreground peer-checked:font-medium peer-checked:text-foreground"
        >{{ option.label }}</span
      >
    </label>
  </div>
</template>
