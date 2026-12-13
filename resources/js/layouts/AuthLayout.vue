<script setup lang="ts">
import StatusMessage from '@/components/StatusMessage.vue';
</script>

<template>
  <div class="flex min-h-screen items-center justify-center px-4 py-12">
    <main class="grid w-full max-w-sm gap-8">
      <StatusMessage />
      <slot />
    </main>
  </div>
</template>
