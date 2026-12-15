<script setup lang="ts">
import { StarIcon } from '@lucide/vue';

defineProps<{
  score: number;
}>();
</script>

<template>
  <span class="inline-flex" role="img" :aria-label="`${score} of 10`">
    <StarIcon
      v-for="star in 10"
      :key="star"
      class="size-4"
      :class="star <= score ? 'fill-foreground text-foreground' : 'text-muted-foreground'"
      aria-hidden="true"
    />
  </span>
</template>
