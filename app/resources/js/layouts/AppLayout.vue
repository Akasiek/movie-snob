<script setup lang="ts">
import Footer from '@/components/Footer.vue';
import Header from '@/components/Header.vue';
import { Toaster } from '@/components/ui/sonner';
</script>

<template>
  <Toaster theme="dark" />
  <div class="flex min-h-screen flex-col">
    <Header />

    <main class="mx-auto w-full max-w-5xl flex-1 px-4 py-8">
      <slot />
    </main>

    <Footer />
  </div>
</template>
