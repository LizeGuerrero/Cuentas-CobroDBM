<template>
  <div style="min-height:100vh; display:flex; align-items:center; justify-content:center; background:var(--bg); padding:2rem;">
    <div class="card" style="width:100%; max-width:420px;">
      <div style="text-align:center; margin-bottom:1.5rem;">
        <div style="font-size:2rem;">✉️</div>
        <h1 style="margin-top:.5rem;">Aceptar invitación</h1>
        <p style="color:var(--text-muted); font-size:.875rem;">
          Completa tu cuenta para acceder al sistema
        </p>
      </div>

      <div v-if="error"   class="alert alert-error">{{ error }}</div>
      <div v-if="success" class="alert alert-success">
        ✅ ¡Bienvenido! Accediendo al sistema...
      </div>

      <form v-if="!success" @submit.prevent="handleAccept">
        <div class="form-group">
          <label>Tu nombre completo</label>
          <input v-model="fullName" required placeholder="Nombre Apellido" />
        </div>
        <div class="form-group">
          <label>Nombre de usuario *</label>
          <input v-model="username" required placeholder="tu.usuario"
                 autocomplete="username" />
          <small style="color:var(--text-muted);">
            Este será tu nombre de acceso para iniciar sesión
          </small>
        </div>
        <div class="form-group">
          <label>Contraseña</label>
          <input v-model="password" type="password" minlength="8" required
                 placeholder="Mínimo 8 caracteres" />
        </div>
        <div class="form-group">
          <label>Confirmar contraseña</label>
          <input v-model="confirm" type="password" required placeholder="Repite la contraseña" />
        </div>

        <button type="submit" class="btn btn-primary" style="width:100%;" :disabled="loading">
          {{ loading ? 'Procesando...' : 'Crear cuenta' }}
        </button>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { usePermissionsStore } from '@/stores/permissions'
import { invitationsApi } from '@/api'

const route  = useRoute()
const router = useRouter()
const auth   = useAuthStore()
const perms  = usePermissionsStore()

const token    = ref((route.query.token as string) || '')
const fullName = ref('')
const username = ref('')
const password = ref('')
const confirm  = ref('')
const error    = ref('')
const success  = ref(false)
const loading  = ref(false)

async function handleAccept() {
  error.value = ''
  if (password.value !== confirm.value) {
    error.value = 'Las contraseñas no coinciden'
    return
  }
  loading.value = true
  try {
    const { data } = await invitationsApi.accept({
      token:     token.value,
      full_name: fullName.value,
      username:  username.value,
      password:  password.value,
    })
    // Iniciar sesión automáticamente
    auth['_setSession'] || (() => {
      auth.token = data.token
      auth.user  = {
        user_id:    data.user_id,
        company_id: data.company_id,
        email:      data.email,
        full_name:  data.full_name,
        roles:      data.roles,
      }
      localStorage.setItem('token', data.token)
      localStorage.setItem('user', JSON.stringify(auth.user))
    })()
    success.value = true
    await perms.load()
    setTimeout(() => router.push('/dashboard'), 1500)
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Error al aceptar la invitación'
  } finally {
    loading.value = false
  }
}
</script>
