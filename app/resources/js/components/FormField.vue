<script setup lang="ts">
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

const props = defineProps<{
  name: string;
  label: string;
  error?: string;
  type?: string;
  autocomplete?: string;
  defaultValue?: string;
  readonly?: boolean;
}>();

const id = `field-${props.name}`;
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
