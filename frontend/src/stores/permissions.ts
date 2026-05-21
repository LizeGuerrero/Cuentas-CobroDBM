import { defineStore } from 'pinia'
import { ref } from 'vue'
import { rolesApi } from '@/api'
import { useAuthStore } from './auth'

export const usePermissionsStore = defineStore('permissions', () => {
  const permissions = ref<Set<string>>(new Set())

  async function load() {
    // Cargar permisos efectivos del usuario actual
    const auth = useAuthStore()
    if (!auth.user) return

    try {
      // Obtener roles del usuario y sus permisos
      const { data: roles } = await rolesApi.list()
      const userRoleNames = auth.user.roles

      for (const role of roles) {
        if (userRoleNames.includes(role.name)) {
          const { data } = await rolesApi.permissions(role.id)
          data.permissions.forEach((p: any) => permissions.value.add(p.code))
        }
      }
    } catch (e) {
      console.error('Error cargando permisos:', e)
    }
  }

  function can(permission: string): boolean {
    const auth = useAuthStore()
    // El Master tiene todo
    if (auth.isMaster) return true
    return permissions.value.has(permission)
  }

  function reset() {
    permissions.value.clear()
  }

  return { permissions, load, can, reset }
})
