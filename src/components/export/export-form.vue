<script setup lang="ts">
import { Download } from "@lucide/vue";
import * as yup from "yup";
import AppForm from "@/components/forms/app-form.vue";
import AppFormInputField from "@/components/forms/app-form-input-field.vue";
import AppFormSwitchField from "@/components/forms/app-form-switch-field.vue";
import type { StartExportPayload } from "@/types";

const emit = defineEmits<{
  start: [payload: StartExportPayload];
}>();

const defaultTimestampFormat = "dd-MM-yyyy_HH-mm-ss";
const defaultCreatedDateFormat = "dd/MM/yyyy HH:mm";
const filenameSafeTimestampPattern = /^[^<>:"/\\|?*\u0000-\u001f]+$/;

const exportSchema = yup.object({
  domain: yup
    .string()
    .trim()
    .required("Domain is required.")
    .matches(
      /^([a-z0-9-]+\.)+[a-z]{2,}$/i,
      "Enter a valid domain like us.i.mi.com.",
    ),
  split: yup.boolean().required(),
  nameByTitle: yup.boolean().required(),
  timestampFormat: yup.string().when(["split", "nameByTitle"], {
    is: (split: boolean, nameByTitle: boolean) => split && !nameByTitle,
    then: (schema) =>
      schema
        .trim()
        .required("Timestamp format is required when naming files by date.")
        .matches(
          filenameSafeTimestampPattern,
          'Use filename-safe separators. These characters are not allowed: < > : " / \\ | ? *',
        ),
    otherwise: (schema) => schema.default(defaultTimestampFormat),
  }),
  createdDateFormat: yup
    .string()
    .trim()
    .required("Created date format is required.")
    .default(defaultCreatedDateFormat),
  exportImages: yup.boolean().required(),
});

const initialValues = {
  domain: "us.i.mi.com",
  split: false,
  nameByTitle: false,
  timestampFormat: defaultTimestampFormat,
  createdDateFormat: defaultCreatedDateFormat,
  exportImages: true,
};

function handleSubmit(values: Record<string, unknown>) {
  const casted = exportSchema.cast(values, {
    stripUnknown: true,
  }) as Omit<StartExportPayload, "outputDir">;
  const payload: StartExportPayload = {
    domain: String(casted.domain ?? "").trim(),
    outputDir: "",
    split: Boolean(casted.split),
    nameByTitle: Boolean(casted.nameByTitle),
    timestampFormat:
      String(casted.timestampFormat ?? defaultTimestampFormat).trim() ||
      defaultTimestampFormat,
    createdDateFormat:
      String(casted.createdDateFormat ?? defaultCreatedDateFormat).trim() ||
      defaultCreatedDateFormat,
    exportImages: Boolean(casted.exportImages),
  };

  emit("start", payload);
}
</script>

<template>
  <AppForm
    :schema="exportSchema"
    :initial-values="initialValues"
    submit-label="Start export"
    submitting-label="Starting..."
    @submit="handleSubmit"
  >
    <template #default="{ values }">
      <AppFormInputField
        name="domain"
        label="Domain"
        placeholder="us.i.mi.com"
        autocomplete="off"
      />

      <AppFormSwitchField
        name="split"
        label="Split notes into files"
        description="One Markdown file per note."
      />

      <template v-if="Boolean(values.split)">
        <AppFormSwitchField
          name="nameByTitle"
          label="Name files by note title"
          description="Untitled notes use the timestamp format."
        />

        <AppFormInputField
          v-if="!Boolean(values.nameByTitle)"
          name="timestampFormat"
          label="Timestamp format"
          placeholder="dd-MM-yyyy_HH-mm-ss"
          description=".NET date format, used in file names."
        />
      </template>

      <AppFormInputField
        name="createdDateFormat"
        label="Created date format"
        placeholder="dd/MM/yyyy HH:mm"
        description=".NET date format, e.g. 05/05/2026 13:42."
      />

      <AppFormSwitchField
        name="exportImages"
        label="Export embedded images"
        description="Saves images and links them in the notes."
      />
    </template>

    <template #submit-icon><Download /></template>
  </AppForm>
</template>
