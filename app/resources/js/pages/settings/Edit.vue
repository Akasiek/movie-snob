<script setup lang="ts">
import { Form, usePage } from '@inertiajs/vue3';
import FormField from '@/components/FormField.vue';
import PageHeading from '@/components/PageHeading.vue';
import SettingsSection from '@/components/SettingsSection.vue';
import { Button } from '@/components/ui/button';

const page = usePage();
</script>

<template>
  <div class="mx-auto max-w-3xl py-6">
    <PageHeading title="Settings" class="mb-10" />

    <SettingsSection title="Username" description="Shown publicly next to your ratings and in your profile URL.">
      <Form action="/settings/profile" method="put" class="grid gap-6" #default="{ errors, processing }">
        <FormField
          name="username"
          label="Username"
          autocomplete="username"
          :default-value="page.props.auth.user?.username"
          :error="errors.username"
        />
        <Button type="submit" class="justify-self-start" :disabled="processing">Save username</Button>
      </Form>
    </SettingsSection>

    <SettingsSection title="Password" description="Changing it logs you out on your other devices.">
      <Form
        action="/settings/password"
        method="put"
        reset-on-success
        :reset-on-error="['current_password', 'password', 'password_confirmation']"
        class="grid gap-6"
        #default="{ errors, processing }"
      >
        <FormField
          name="current_password"
          label="Current password"
          type="password"
          autocomplete="current-password"
          :error="errors.current_password"
        />
        <FormField
          name="password"
          label="New password"
          type="password"
          autocomplete="new-password"
          :error="errors.password"
        />
        <FormField
          name="password_confirmation"
          label="Confirm new password"
          type="password"
          autocomplete="new-password"
          :error="errors.password_confirmation"
        />
        <Button type="submit" class="justify-self-start" :disabled="processing">Update password</Button>
      </Form>
    </SettingsSection>

    <SettingsSection
      title="Delete account"
      description="Permanently deletes your account with all your ratings, reviews, likes and comments. This can't be undone."
    >
      <Form
        action="/settings/account"
        method="delete"
        :reset-on-error="['current_password']"
        class="grid gap-6"
        #default="{ errors, processing }"
      >
        <FormField
          id="delete-account-password"
          name="current_password"
          label="Current password"
          type="password"
          autocomplete="current-password"
          :error="errors.current_password"
        />
        <Button type="submit" variant="destructive" class="justify-self-start" :disabled="processing">
          Delete account
        </Button>
      </Form>
    </SettingsSection>
  </div>
</template>
