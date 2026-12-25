<script setup lang="ts">
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldLabel,
  FieldTitle,
} from "@/components/ui/field";

withDefaults(
  defineProps<{
    fieldId?: string;
    label: string;
    description?: string;
    error?: string;
  }>(),
  {
    fieldId: undefined,
    description: "",
    error: "",
  },
);
</script>

<template>
  <Field
    class="grid items-start gap-x-12 gap-y-3 py-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)]"
  >
    <FieldContent
      class="gap-1"
      :class="{ 'justify-center lg:min-h-9': !description }"
    >
      <FieldLabel v-if="fieldId" :for="fieldId">{{ label }}</FieldLabel>
      <FieldTitle v-else>{{ label }}</FieldTitle>
      <FieldDescription v-if="description">{{ description }}</FieldDescription>
    </FieldContent>
    <div class="grid min-w-0 gap-2">
      <slot />
      <FieldError :errors="error ? [error] : []" />
    </div>
  </Field>
</template>
