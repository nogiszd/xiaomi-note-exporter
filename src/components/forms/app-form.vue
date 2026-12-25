<script setup lang="ts">
import type { AnyObjectSchema } from "yup";
import { Button } from "@/components/ui/button";

const props = withDefaults(
  defineProps<{
    schema: AnyObjectSchema;
    initialValues: object;
    submitLabel?: string;
    submittingLabel?: string;
    submitDisabled?: boolean;
  }>(),
  {
    submitLabel: "Submit",
    submittingLabel: "Submitting...",
    submitDisabled: false,
  },
);

const emit = defineEmits<{
  submit: [values: Record<string, unknown>];
}>();

const {
  handleSubmit,
  values,
  errors,
  isSubmitting,
  setFieldValue,
  setFieldError,
  resetForm,
} = useYupForm(props.schema, props.initialValues as Record<string, unknown>);

const onSubmit = handleSubmit(async (formValues) => {
  emit("submit", formValues as Record<string, unknown>);
});
</script>

<template>
  <form novalidate @submit="onSubmit">
    <div class="divide-y border-b">
      <slot
        :values="values"
        :errors="errors"
        :is-submitting="isSubmitting"
        :set-field-value="setFieldValue"
        :set-field-error="setFieldError"
        :reset-form="resetForm"
      />
    </div>
    <div class="flex flex-wrap items-center gap-3 pt-6">
      <slot name="footer" :is-submitting="isSubmitting">
        <Button
          type="submit"
          size="lg"
          :disabled="submitDisabled || isSubmitting"
        >
          <slot name="submit-icon" />
          {{ isSubmitting ? submittingLabel : submitLabel }}
        </Button>
      </slot>
    </div>
  </form>
</template>
