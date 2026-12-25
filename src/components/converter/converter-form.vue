<script setup lang="ts">
import { FileJson2 } from "@lucide/vue";
import * as yup from "yup";
import AppForm from "@/components/forms/app-form.vue";
import AppFormPathField from "@/components/forms/app-form-path-field.vue";
import AppFormRow from "@/components/forms/app-form-row.vue";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";

const emit = defineEmits<{
  convert: [sourcePath: string, outputPath: string];
}>();

const props = withDefaults(
  defineProps<{
    initialSourcePath?: string;
    busy?: boolean;
  }>(),
  {
    initialSourcePath: "",
    busy: false,
  },
);

const converterSchema = yup.object({
  sourcePath: yup.string().trim().required("Source path is required."),
  outputPath: yup
    .string()
    .trim()
    .required("Output path is required.")
    .test("json-extension", "Output path must end with .json", (value) => {
      if (!value) {
        return false;
      }
      return value.toLowerCase().endsWith(".json");
    }),
});

const initialValues = {
  sourcePath: props.initialSourcePath,
  outputPath: "",
};
const sourceMode = ref<"file" | "directory">("file");
const sourcePlaceholder = computed(() =>
  sourceMode.value === "file"
    ? `C:\\User\\Documents\\Xiaomi Note Exporter\\exported_notes_01-01-2026_12-00-00.md`
    : `C:\\User\\Documents\\Xiaomi Note Exporter\\exported_notes_01-01-2026_12-00-00`,
);

function handleSubmit(values: Record<string, unknown>) {
  const casted = converterSchema.cast(values, { stripUnknown: true }) as {
    sourcePath: string;
    outputPath: string;
  };

  emit("convert", casted.sourcePath.trim(), casted.outputPath.trim());
}
</script>

<template>
  <AppForm
    :schema="converterSchema"
    :initial-values="initialValues"
    :submit-label="busy ? 'Converting...' : 'Convert'"
    :submit-disabled="busy"
    submitting-label="Converting..."
    @submit="handleSubmit"
  >
    <template #default>
      <AppFormRow label="Source">
        <Tabs v-model="sourceMode">
          <TabsList aria-label="Source">
            <TabsTrigger value="file" class="px-4">File</TabsTrigger>
            <TabsTrigger value="directory" class="px-4">Folder</TabsTrigger>
          </TabsList>
        </Tabs>
      </AppFormRow>
      <AppFormPathField
        name="sourcePath"
        :label="sourceMode === 'file' ? 'Markdown file' : 'Markdown folder'"
        :mode="sourceMode"
        dialog-title="Select source path"
        :placeholder="sourcePlaceholder"
        :filters="[{ name: 'Markdown', extensions: ['md', 'markdown'] }]"
      />
      <AppFormPathField
        name="outputPath"
        label="Output file"
        mode="file"
        operation="save"
        dialog-title="Save output JSON file"
        :placeholder="`C:\\User\\Documents\\Xiaomi Note Exporter\\exported_notes.json`"
        :filters="[{ name: 'JSON', extensions: ['json'] }]"
      />
    </template>

    <template #submit-icon><FileJson2 /></template>
  </AppForm>
</template>
