<script setup lang="ts">
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

const props = defineProps<{
  id?: string;
  name: string;
  label: string;
  error?: string;
  type?: string;
  autocomplete?: string;
  defaultValue?: string;
  readonly?: boolean;
}>();

// Pass `id` when two forms on one page share a field name.
const id = props.id ?? `field-${props.name}`;
</script>

<template>
  <div class="grid gap-2">
    <Label :for="id" class="text-xs tracking-widest text-muted-foreground uppercase">{{ label }}</Label>
    <Input
      :id="id"
      :name="name"
      :type="type ?? 'text'"
      :autocomplete="autocomplete"
      :default-value="defaultValue"
      :readonly="readonly"
      :aria-invalid="error ? true : undefined"
      :aria-describedby="error ? `${id}-error` : undefined"
    />
    <p v-if="error" :id="`${id}-error`" class="text-sm text-destructive">{{ error }}</p>
  </div>
</template>
