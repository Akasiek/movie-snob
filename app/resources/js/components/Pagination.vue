<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{
  page: number;
  totalPages: number;
  pageUrl: (page: number) => string;
}>();
</script>

<template>
  <nav v-if="totalPages > 1" aria-label="Pagination" class="flex justify-between border-t pt-6 text-sm">
    <Link v-if="page > 1" :href="pageUrl(page - 1)" class="hover:underline">← Previous</Link>
    <span v-else />
    <span class="text-muted-foreground">Page {{ page }} of {{ totalPages }}</span>
    <Link v-if="page < totalPages" :href="pageUrl(page + 1)" class="hover:underline">Next →</Link>
    <span v-else />
  </nav>
</template>
