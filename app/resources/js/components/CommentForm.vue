<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { Button } from '@/components/ui/button';
import { Textarea } from '@/components/ui/textarea';

defineProps<{
  action: string;
  method: 'post' | 'put';
  body?: string;
  submitLabel: string;
}>();

const emit = defineEmits<{
  saved: [];
  cancel: [];
}>();
</script>

<template>
  <Form
    :action="action"
    :method="method"
    class="grid gap-2"
    reset-on-success
    :options="{ preserveScroll: true }"
    #default="{ errors, processing }"
    @success="emit('saved')"
  >
    <Textarea
      name="body"
      maxlength="2000"
      rows="3"
      aria-label="Comment"
      :default-value="body ?? ''"
      :aria-invalid="errors.body ? true : undefined"
    />
    <p v-if="errors.body" class="text-sm text-destructive">{{ errors.body }}</p>
    <div class="flex gap-2">
      <Button type="submit" size="sm" :disabled="processing">{{ submitLabel }}</Button>
      <Button v-if="method === 'put'" type="button" variant="ghost" size="sm" @click="emit('cancel')">Cancel</Button>
    </div>
  </Form>
</template>
