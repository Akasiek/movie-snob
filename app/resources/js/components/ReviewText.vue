<script setup lang="ts">
import { useResizeObserver } from '@vueuse/core';
import { ref, useTemplateRef } from 'vue';
import { Button } from '@/components/ui/button';

defineProps<{
  review: string;
}>();

const text = useTemplateRef('text');
const expanded = ref(false);
const clamped = ref(false);

// Clamping depends on the rendered width, so re-measure whenever the text box resizes.
useResizeObserver(text, () => {
  clamped.value = !!text.value && text.value.scrollHeight > text.value.clientHeight;
});
</script>

<template>
  <div class="grid justify-items-start gap-1">
    <p ref="text" class="leading-relaxed whitespace-pre-line" :class="{ 'line-clamp-4': !expanded }">{{ review }}</p>
    <Button v-if="clamped && !expanded" variant="link" size="sm" class="h-auto p-0" @click="expanded = true">
      Read more
    </Button>
  </div>
</template>
