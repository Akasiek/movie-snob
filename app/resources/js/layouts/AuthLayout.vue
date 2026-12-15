<script setup lang="ts">
import { Toaster } from '@/components/ui/sonner';
</script>

<template>
  <Toaster theme="dark" />
  <div class="flex min-h-screen items-center justify-center px-4 py-12">
    <main class="grid w-full max-w-sm gap-8">
      <slot />
    </main>
  </div>
</template>
