<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import MovieSearch from '@/components/MovieSearch.vue';
import UserMenu from '@/components/UserMenu.vue';
import { Button } from '@/components/ui/button';

const page = usePage();
</script>

<template>
  <header class="relative z-10 border-b bg-background">
    <nav class="mx-auto flex h-14 max-w-5xl items-center gap-4 px-4">
      <Link href="/" class="font-heading text-2xl tracking-tight">{{ page.props.name }}</Link>

      <MovieSearch class="ml-auto w-full max-w-xs" />

      <div class="flex items-center gap-2">
        <UserMenu v-if="page.props.auth.user" :username="page.props.auth.user.username" />
        <template v-else>
          <Button variant="ghost" as-child>
            <Link href="/login">Log in</Link>
          </Button>
          <Button as-child>
            <Link href="/register">Sign up</Link>
          </Button>
        </template>
      </div>
    </nav>
  </header>
</template>
