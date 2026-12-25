<script setup lang="ts">
import { useField } from "vee-validate";
import AppFormRow from "@/components/forms/app-form-row.vue";
import { Switch } from "@/components/ui/switch";

const props = withDefaults(
  defineProps<{
    name: string;
    label: string;
    description?: string;
    disabled?: boolean;
  }>(),
  {
    description: "",
    disabled: false,
  },
);

const { value, errorMessage, setValue } = useField<boolean>(() => props.name);
const fieldId = computed(() => `field-${props.name.replace(/[^a-zA-Z0-9_-]/g, "-")}`);
</script>

<template>
  <AppFormRow
    :field-id="fieldId"
    :label="label"
    :description="description"
    :error="errorMessage"
  >
    <Switch
      :id="fieldId"
      :disabled="disabled"
      :model-value="Boolean(value)"
      @update:model-value="setValue(Boolean($event))"
    />
  </AppFormRow>
</template>
