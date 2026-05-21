<template>
  <div>
    <h1 style="margin-bottom:1.25rem;">Auditoría del sistema</h1>

    <div class="card" style="margin-bottom:1.25rem;">
      <div style="display:flex; gap:.75rem; align-items:flex-end; flex-wrap:wrap;">
        <div class="form-group" style="margin:0;">
          <label>Entidad</label>
          <select v-model="filters.entity" @change="load">
            <option value="">Todas</option>
            <option value="charge_accounts">Cuentas</option>
            <option value="users">Usuarios</option>
            <option value="invitations">Invitaciones</option>
            <option value="roles">Roles</option>
            <option value="consecutives">Consecutivos</option>
            <option value="legal_templates">Plantillas</option>
          </select>
        </div>
        <div class="form-group" style="margin:0;">
          <label>Acción</label>
          <select v-model="filters.action" @change="load">
            <option value="">Todas</option>
            <option value="create_account">Crear cuenta</option>
            <option value="edit_account">Editar cuenta</option>
            <option value="delete_account">Eliminar cuenta</option>
            <option value="change_status">Cambiar estado</option>
            <option value="login">Login</option>
            <option value="invite_user">Invitar usuario</option>
            <option value="accept_invitation">Aceptar invitación</option>
          </select>
        </div>
        <button @click="clearFilters" class="btn btn-outline btn-sm">Limpiar</button>
      </div>
    </div>

    <div class="card">
      <div v-if="loading" style="text-align:center; padding:3rem; color:var(--text-muted);">Cargando...</div>
      <div v-else-if="logs.length === 0" style="text-align:center; padding:3rem; color:var(--text-muted);">
        No hay registros de auditoría
      </div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Fecha</th>
              <th>Acción</th>
              <th>Entidad</th>
              <th>Usuario</th>
              <th>Detalle</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="log in logs" :key="log.id">
              <td style="white-space:nowrap; font-size:.8rem; color:var(--text-muted);">
                {{ new Date(log.created_at).toLocaleString('es-CO') }}
              </td>
              <td>
                <code style="background:#f8f9fb; padding:.15rem .35rem; border-radius:3px; font-size:.8rem;">
                  {{ log.action }}
                </code>
              </td>
              <td style="text-transform:capitalize;">{{ log.entity?.replace('_', ' ') }}</td>
              <td style="font-size:.875rem;">{{ log.user_name || log.user_id?.slice(0,8) }}</td>
              <td style="font-size:.8rem; color:var(--text-muted); max-width:200px;
                         overflow:hidden; text-overflow:ellipsis; white-space:nowrap;"
                  :title="JSON.stringify(log.details)">
                {{ log.details ? JSON.stringify(log.details) : '—' }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <div style="display:flex; justify-content:flex-end; gap:.5rem; margin-top:1rem;">
        <button @click="prevPage" :disabled="page <= 1" class="btn btn-sm btn-outline">← Anterior</button>
        <span style="font-size:.8rem; color:var(--text-muted); align-self:center;">Página {{ page }}</span>
        <button @click="nextPage" :disabled="logs.length < perPage" class="btn btn-sm btn-outline">Siguiente →</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { reportsApi } from '@/api'

const logs    = ref<any[]>([])
const loading = ref(true)
const page    = ref(1)
const perPage = 50
const filters = ref({ entity: '', action: '' })

onMounted(load)

async function load() {
  loading.value = true
  const params: any = { page: page.value, per_page: perPage }
  if (filters.value.entity) params.entity = filters.value.entity
  if (filters.value.action) params.action = filters.value.action
  const { data } = await reportsApi.audit(params)
  logs.value = data.logs
  loading.value = false
}

function clearFilters() {
  filters.value = { entity: '', action: '' }
  page.value = 1
  load()
}
function prevPage() { if (page.value > 1) { page.value--; load() } }
function nextPage() { page.value++; load() }
</script>
