<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { HeartIcon } from '@lucide/vue';
import { computed } from 'vue';

const props = defineProps<{
  ratingId: number;
  count: number;
  liked: boolean;
}>();

const page = usePage();
const label = computed(() => `${props.count} ${props.count === 1 ? 'like' : 'likes'}`);
</script>

<template>
  <Link
    v-if="page.props.auth.user"
    :href="`/ratings/${ratingId}/like`"
    :method="liked ? 'delete' : 'put'"
    as="button"
    preserve-scroll
    :aria-pressed="liked"
    class="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
  >
    <HeartIcon class="size-4" :class="{ 'fill-foreground text-foreground': liked }" aria-hidden="true" />
    {{ label }}
  </Link>
  <span v-else-if="count" class="inline-flex items-center gap-1.5 text-sm text-muted-foreground">
    <HeartIcon class="size-4" aria-hidden="true" />
    {{ label }}
  </span>
</template>
