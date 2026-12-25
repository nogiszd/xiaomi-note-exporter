<script setup lang="ts">
import { useField } from "vee-validate";
import AppFormRow from "@/components/forms/app-form-row.vue";
import { Input } from "@/components/ui/input";

const props = withDefaults(
  defineProps<{
    name: string;
    label: string;
    placeholder?: string;
    type?: string;
    description?: string;
    autocomplete?: string;
    disabled?: boolean;
  }>(),
  {
    placeholder: "",
    type: "text",
    description: "",
    autocomplete: "off",
    disabled: false,
  },
);

const { value, errorMessage, handleBlur } = useField<string>(() => props.name);
const fieldId = computed(() => `field-${props.name.replace(/[^a-zA-Z0-9_-]/g, "-")}`);
</script>

<template>
  <AppFormRow
    :field-id="fieldId"
    :label="label"
    :description="description"
    :error="errorMessage"
  >
    <Input
      :id="fieldId"
      :model-value="value"
      :placeholder="placeholder"
      :type="type"
      :autocomplete="autocomplete"
      :disabled="disabled"
      :aria-invalid="Boolean(errorMessage)"
      @update:model-value="value = String($event)"
      @blur="handleBlur"
    />
  </AppFormRow>
</template>
