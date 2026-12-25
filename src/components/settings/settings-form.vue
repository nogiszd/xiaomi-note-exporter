<script setup lang="ts">
import { FolderOpen, Save } from "@lucide/vue";
import * as yup from "yup";
import AppForm from "@/components/forms/app-form.vue";
import AppFormRow from "@/components/forms/app-form-row.vue";
import AppFormPathField from "@/components/forms/app-form-path-field.vue";
import { Button } from "@/components/ui/button";
import ThemePicker from "@/components/settings/theme-picker.vue";
import type { AppSettings } from "@/types";

const settingsStore = useSettingsStore();
const saveMessage = ref("");

const settingsSchema = yup.object({
  defaultExportDir: yup
    .string()
    .trim()
    .required("Default export directory is required."),
});

const formKey = computed(() => settingsStore.settings.defaultExportDir);

const initialValues = computed(() => ({
  defaultExportDir: settingsStore.settings.defaultExportDir,
}));

async function saveSettings(values: Record<string, unknown>) {
  const casted = settingsSchema.cast(values, {
    stripUnknown: true,
  }) as Pick<AppSettings, "defaultExportDir">;
  await settingsStore.save({
    defaultExportDir: casted.defaultExportDir.trim(),
    theme: settingsStore.settings.theme,
  });
  saveMessage.value = "Settings saved.";
}

async function openDefaultDirectory() {
  if (!settingsStore.settings.defaultExportDir) {
    return;
  }
  await openInExplorer(settingsStore.settings.defaultExportDir);
}

onMounted(() => {
  if (!settingsStore.loaded) {
    void settingsStore.load();
  }
});
</script>

<template>
  <p v-if="!settingsStore.loaded" class="text-muted-foreground">
    Loading settings...
  </p>

  <AppForm
    v-else
    :key="formKey"
    :schema="settingsSchema"
    :initial-values="initialValues"
    @submit="saveSettings"
  >
    <template #default>
      <AppFormPathField
        name="defaultExportDir"
        label="Export folder"
        mode="directory"
        dialog-title="Select export folder"
        placeholder="C:\Users\you\Documents\Xiaomi Note Exporter"
      />

      <AppFormRow label="Theme">
        <ThemePicker />
      </AppFormRow>
    </template>

    <template #footer>
      <Button type="submit" size="lg" :disabled="settingsStore.loading">
        <Save />
        Save settings
      </Button>
      <Button
        type="button"
        size="lg"
        variant="outline"
        @click="openDefaultDirectory"
      >
        <FolderOpen />
        Open export folder
      </Button>
      <p
        v-if="settingsStore.error"
        role="alert"
        class="text-sm text-destructive"
      >
        {{ settingsStore.error }}
      </p>
      <p
        v-else-if="saveMessage"
        role="status"
        class="text-sm text-muted-foreground"
      >
        {{ saveMessage }}
      </p>
    </template>
  </AppForm>
</template>
