<script setup lang="ts">
import { ref } from 'vue';
import ReviewText from '@/components/ReviewText.vue';
import { Button } from '@/components/ui/button';

defineProps<{
  review: string;
}>();

const revealed = ref(false);
</script>

<template>
  <ReviewText v-if="revealed" :review="review" />
  <p v-else class="flex flex-wrap items-center gap-x-2 text-sm text-muted-foreground">
    This review contains spoilers.
    <Button variant="link" size="sm" class="h-auto p-0" @click="revealed = true">Show review</Button>
  </p>
</template>
