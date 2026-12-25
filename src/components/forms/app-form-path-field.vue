<script setup lang="ts">
import { useField } from "vee-validate";
import { FolderOpen, FileSearch, X } from "@lucide/vue";
import { open, save, type DialogFilter } from "@tauri-apps/plugin-dialog";
import AppFormRow from "@/components/forms/app-form-row.vue";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";

const props = withDefaults(
  defineProps<{
    name: string;
    label: string;
    mode?: "directory" | "file";
    operation?: "open" | "save";
    placeholder?: string;
    description?: string;
    dialogTitle?: string;
    filters?: DialogFilter[];
    disabled?: boolean;
  }>(),
  {
    mode: "directory",
    operation: "open",
    placeholder: "",
    description: "",
    dialogTitle: "",
    filters: () => [],
    disabled: false,
  },
);

const { value, errorMessage, handleBlur, setValue } = useField<string>(
  () => props.name,
);
const fieldId = computed(
  () => `field-${props.name.replace(/[^a-zA-Z0-9_-]/g, "-")}`,
);
const isPicking = ref(false);

const browseLabel = computed(() =>
  props.mode === "file" && props.operation === "save" ? "Save as" : "Browse",
);
const browseIcon = computed(() =>
  props.mode === "directory" ? FolderOpen : FileSearch,
);
const resolvedDialogTitle = computed(() => {
  if (props.dialogTitle.trim()) {
    return props.dialogTitle;
  }
  if (props.mode === "directory") {
    return "Select folder";
  }
  return props.operation === "save" ? "Save file as" : "Select file";
});

async function browsePath() {
  if (props.disabled || isPicking.value) {
    return;
  }

  isPicking.value = true;
  try {
    const selection =
      props.mode === "file" && props.operation === "save"
        ? await save({
            title: resolvedDialogTitle.value,
            defaultPath: value.value || undefined,
            filters: props.filters,
          })
        : await open({
            title: resolvedDialogTitle.value,
            defaultPath: value.value || undefined,
            directory: props.mode === "directory",
            multiple: false,
            filters: props.mode === "file" ? props.filters : undefined,
          });

    if (typeof selection === "string") {
      setValue(selection);
      handleBlur();
    }
  } finally {
    isPicking.value = false;
  }
}

function clearPath() {
  setValue("");
  handleBlur();
}
</script>

<template>
  <AppFormRow
    :field-id="fieldId"
    :label="label"
    :description="description"
    :error="errorMessage"
  >
    <div
      class="flex h-9 items-center gap-1 rounded-md border border-input pr-1 shadow-xs transition-[color,box-shadow] has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-3 has-[input:focus-visible]:ring-ring/50 has-[input[aria-invalid=true]]:border-destructive dark:bg-input/30"
      :class="{ 'opacity-50': disabled }"
    >
      <Input
        :id="fieldId"
        :model-value="value"
        :placeholder="placeholder"
        :title="value"
        :disabled="disabled"
        :aria-invalid="Boolean(errorMessage)"
        autocomplete="off"
        class="h-full flex-1 border-0 pr-1 text-ellipsis shadow-none focus-visible:ring-0 disabled:opacity-100 aria-invalid:ring-0 dark:bg-transparent"
        @update:model-value="setValue(String($event))"
        @blur="handleBlur"
      />
      <Button
        v-if="value"
        type="button"
        variant="ghost"
        size="icon"
        aria-label="Clear path"
        class="size-7 rounded-sm text-muted-foreground"
        :disabled="disabled || isPicking"
        @click="clearPath"
      >
        <X />
      </Button>
      <span class="h-4 w-px bg-input" aria-hidden="true" />
      <Button
        type="button"
        variant="ghost"
        size="sm"
        class="h-7 rounded-sm px-2.5"
        :disabled="disabled || isPicking"
        @click="browsePath"
      >
        <component :is="browseIcon" />
        {{ browseLabel }}
      </Button>
    </div>
  </AppFormRow>
</template>
