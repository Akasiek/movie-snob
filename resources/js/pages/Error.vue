<script setup lang="ts">
defineProps<{
  error: {
    status: number;
    message: string;
  };
}>();

const customMsg: Record<number, string> = {
  404: 'Are you lost, little one?',
  403: "You shouldn't be here!",
};
</script>

<template>
  <div class="flex min-h-screen items-center justify-center px-6">
    <main class="flex flex-col items-center gap-5">
      <h1 class="font-serif text-5xl">
        {{ customMsg[error.status] ?? error.message }}
      </h1>

      <hr class="w-24 border-t border-dragon-black-1/50 dark:border-canvas-white-5/50" />

      <p>
        {{ error.status }}
      </p>
    </main>
  </div>
</template>
