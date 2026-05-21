<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <h1>Usuarios</h1>
      <button @click="showInvite = true" class="btn btn-primary">+ Invitar usuario</button>
    </div>

    <!-- Modal de invitación -->
    <div v-if="showInvite"
         style="position:fixed; inset:0; background:rgba(0,0,0,.4); display:flex; align-items:center; justify-content:center; z-index:100;">
      <div class="card" style="width:100%; max-width:420px; position:relative;">
        <button @click="showInvite = false"
                style="position:absolute; top:1rem; right:1rem; background:none; border:none; cursor:pointer; font-size:1.25rem;">✕</button>
        <h2 style="margin-bottom:1.25rem;">Invitar usuario</h2>

        <div v-if="inviteSuccess" class="alert alert-success">
          ✅ Invitación enviada a {{ inviteForm.email }}
        </div>
        <div v-if="inviteError" class="alert alert-error">{{ inviteError }}</div>

        <form v-if="!inviteSuccess" @submit.prevent="sendInvite">
          <div class="form-group">
            <label>Email</label>
            <input v-model="inviteForm.email" type="email" required placeholder="usuario@empresa.com" />
          </div>
          <div class="form-group">
            <label>Rol inicial</label>
            <select v-model="inviteForm.role_id">
              <option value="">Sin rol asignado</option>
              <option v-for="r in roles" :key="r.id" :value="r.id">{{ r.name }}</option>
            </select>
          </div>
          <div style="display:flex; gap:.75rem;">
            <button type="submit" class="btn btn-primary" :disabled="inviteLoading">
              {{ inviteLoading ? 'Enviando...' : 'Enviar invitación' }}
            </button>
            <button type="button" @click="showInvite = false" class="btn btn-outline">Cancelar</button>
          </div>
        </form>
      </div>
    </div>

    <!-- Lista de usuarios -->
    <div class="card">
      <div v-if="loading" style="text-align:center; padding:3rem; color:var(--text-muted);">
        Cargando usuarios...
      </div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Nombre</th>
              <th>Email</th>
              <th>Roles</th>
              <th>Estado</th>
              <th>Último acceso</th>
              <th>Acciones</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="u in users" :key="u.id">
              <td><strong>{{ u.full_name }}</strong></td>
              <td>{{ u.email }}</td>
              <td>
                <span v-for="r in userRoles[u.id]" :key="r"
                      class="badge" style="background:#ede9fe; color:#4f46e5; margin-right:.25rem;">
                  {{ r }}
                </span>
              </td>
              <td>
                <span :class="u.active ? 'badge-pagada' : 'badge-anulada'" class="badge">
                  {{ u.active ? 'Activo' : 'Inactivo' }}
                </span>
              </td>
              <td style="font-size:.8rem; color:var(--text-muted);">
                {{ u.last_login ? new Date(u.last_login).toLocaleString('es-CO') : 'Nunca' }}
              </td>
              <td>
                <button @click="toggleActive(u)"
                        :class="u.active ? 'btn btn-sm' : 'btn btn-sm btn-primary'"
                        :style="u.active ? 'background:var(--danger);color:#fff;border-color:var(--danger);' : ''">
                  {{ u.active ? 'Desactivar' : 'Activar' }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { usersApi, rolesApi, invitationsApi } from '@/api'

const users     = ref<any[]>([])
const roles     = ref<any[]>([])
const userRoles = ref<Record<string, string[]>>({})
const loading   = ref(true)
const showInvite   = ref(false)
const inviteLoading = ref(false)
const inviteSuccess = ref(false)
const inviteError   = ref('')
const inviteForm = ref({ email: '', role_id: '' })

onMounted(async () => {
  const [{ data: u }, { data: r }] = await Promise.all([
    usersApi.list(),
    rolesApi.list(),
  ])
  users.value = u
  roles.value = r
  // Cargar roles de cada usuario
  for (const user of u) {
    try {
      const { data: ur } = await rolesApi.list()
      // En un sistema real, pedir roles por usuario
      userRoles.value[user.id] = user.roles || []
    } catch { userRoles.value[user.id] = [] }
  }
  loading.value = false
})

async function sendInvite() {
  inviteError.value = ''
  inviteLoading.value = true
  try {
    const payload: any = { email: inviteForm.value.email }
    if (inviteForm.value.role_id) payload.role_id = inviteForm.value.role_id
    await invitationsApi.create(payload)
    inviteSuccess.value = true
  } catch (e: any) {
    inviteError.value = e.response?.data?.error || 'Error al enviar la invitación'
  } finally {
    inviteLoading.value = false
  }
}

async function toggleActive(user: any) {
  const msg = user.active ? '¿Desactivar este usuario?' : '¿Activar este usuario?'
  if (!confirm(msg)) return
  await usersApi.update(user.id, { active: !user.active })
  user.active = !user.active
}
</script>
