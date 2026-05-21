<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <h1>Roles y permisos</h1>
      <button @click="showCreate = true" class="btn btn-primary">+ Nuevo rol</button>
    </div>

    <!-- Lista de roles -->
    <div class="card">
      <div v-for="role in roles" :key="role.id"
           style="padding:1rem; border:1px solid var(--border); border-radius:var(--radius); margin-bottom:.75rem;">
        <div style="display:flex; justify-content:space-between; align-items:center;">
          <div>
            <strong>{{ role.name }}</strong>
            <span v-if="role.is_master" class="badge" style="background:#fef3c7; color:#92400e; margin-left:.5rem;">
              Master
            </span>
            <div style="font-size:.8rem; color:var(--text-muted); margin-top:.2rem;">
              {{ role.description }}
            </div>
          </div>
          <div style="display:flex; gap:.5rem;">
            <button @click="loadPerms(role)" class="btn btn-sm btn-outline">Ver permisos</button>
            <button v-if="!role.is_master" @click="deleteRole(role.id)" class="btn btn-sm"
                    style="background:var(--danger); color:#fff; border-color:var(--danger);">
              Eliminar
            </button>
          </div>
        </div>
        <div v-if="selectedRole?.id === role.id && rolePerms.length" style="margin-top:.75rem;">
          <div style="display:flex; flex-wrap:wrap; gap:.35rem;">
            <span v-for="p in rolePerms" :key="p.code" class="badge"
                  style="background:#ede9fe; color:#4f46e5;">
              {{ p.code }}
            </span>
          </div>
        </div>
      </div>
    </div>

    <!-- Modal nuevo rol -->
    <div v-if="showCreate"
         style="position:fixed; inset:0; background:rgba(0,0,0,.4); display:flex; align-items:center; justify-content:center; z-index:100; padding:1rem;">
      <div class="card" style="width:100%; max-width:560px; max-height:90vh; overflow-y:auto; position:relative;">
        <button @click="showCreate = false"
                style="position:absolute; top:1rem; right:1rem; background:none; border:none; cursor:pointer; font-size:1.25rem;">✕</button>
        <h2 style="margin-bottom:1.25rem;">Nuevo rol</h2>

        <form @submit.prevent="createRole">
          <div class="form-group">
            <label>Nombre del rol</label>
            <input v-model="newRole.name" required />
          </div>
          <div class="form-group">
            <label>Descripción</label>
            <input v-model="newRole.description" />
          </div>
          <div class="form-group">
            <label>Permisos</label>
            <div style="display:grid; grid-template-columns:1fr 1fr; gap:.5rem; max-height:300px; overflow-y:auto; padding:.5rem; border:1px solid var(--border); border-radius:var(--radius);">
              <label v-for="p in allPermissions" :key="p.code"
                     style="display:flex; align-items:center; gap:.4rem; cursor:pointer; font-size:.875rem; font-weight:400;">
                <input type="checkbox" v-model="newRole.permission_codes" :value="p.code" />
                {{ p.code }}
                <span style="font-size:.75rem; color:var(--text-muted);">({{ p.module }})</span>
              </label>
            </div>
          </div>
          <div style="display:flex; gap:.75rem;">
            <button type="submit" class="btn btn-primary" :disabled="creating">
              {{ creating ? 'Creando...' : 'Crear rol' }}
            </button>
            <button type="button" @click="showCreate = false" class="btn btn-outline">Cancelar</button>
          </div>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { rolesApi } from '@/api'
import api from '@/api/client'

const roles          = ref<any[]>([])
const allPermissions = ref<any[]>([])
const selectedRole   = ref<any>(null)
const rolePerms      = ref<any[]>([])
const showCreate     = ref(false)
const creating       = ref(false)

const newRole = ref({
  name: '', description: '', permission_codes: [] as string[]
})

onMounted(async () => {
  const [{ data: r }, { data: p }] = await Promise.all([
    rolesApi.list(),
    api.get('/permissions'),
  ])
  roles.value = r
  allPermissions.value = p
})

async function loadPerms(role: any) {
  if (selectedRole.value?.id === role.id) { selectedRole.value = null; return }
  selectedRole.value = role
  const { data } = await rolesApi.permissions(role.id)
  rolePerms.value = data.permissions
}

async function createRole() {
  creating.value = true
  try {
    await rolesApi.create(newRole.value)
    const { data } = await rolesApi.list()
    roles.value = data
    showCreate.value = false
    newRole.value = { name: '', description: '', permission_codes: [] }
  } finally {
    creating.value = false
  }
}

async function deleteRole(id: string) {
  if (!confirm('¿Eliminar este rol?')) return
  await rolesApi.delete(id)
  roles.value = roles.value.filter(r => r.id !== id)
}
</script>
