<script setup lang="ts">
import { StarIcon } from '@lucide/vue';
import { ref } from 'vue';

const props = defineProps<{
  name: string;
  defaultValue?: number;
  invalid?: boolean;
}>();

const selected = ref(props.defaultValue ?? 0);
const hovered = ref(0);

const isFilled = (star: number) => star <= (hovered.value || selected.value);
</script>

<template>
  <div class="flex" @mouseleave="hovered = 0">
    <label v-for="star in 10" :key="star" class="cursor-pointer p-0.5" @mouseenter="hovered = star">
      <input
        v-model="selected"
        type="radio"
        class="peer sr-only"
        :name="name"
        :value="star"
        :aria-invalid="invalid ? true : undefined"
        required
      />
      <StarIcon
        class="size-6 transition-colors peer-focus-visible:rounded-sm peer-focus-visible:ring-2 peer-focus-visible:ring-ring"
        :class="isFilled(star) ? 'fill-foreground text-foreground' : 'text-muted-foreground'"
        aria-hidden="true"
      />
      <span class="sr-only">{{ star }} of 10</span>
    </label>
  </div>
</template>
