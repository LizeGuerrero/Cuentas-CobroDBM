<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <div>
        <h1>Terceros</h1>
        <p style="color:var(--text-muted); font-size:.875rem; margin-top:.25rem;">
          Proveedores, contratistas y acreedores que reciben pagos de la empresa
        </p>
      </div>
      <RouterLink to="/terceros/new" class="btn btn-primary">+ Registrar tercero</RouterLink>
    </div>

    <div class="card" style="margin-bottom:1rem; background:#fffbeb; border-color:#fcd34d;">
      <p style="font-size:.8rem; color:#92400e; margin:0;">
        <strong>¿Qué es un tercero?</strong> Persona natural o jurídica que le presta servicios
        o vende bienes a su empresa, y que no está obligada a emitir factura electrónica.
        Ejemplos: contratistas independientes, arrendadores, prestadores de servicios ocasionales.
      </p>
    </div>

    <div class="card">
      <div v-if="loading" style="text-align:center; padding:3rem; color:var(--text-muted);">
        Cargando terceros...
      </div>
      <div v-else-if="terceros.length === 0"
           style="text-align:center; padding:3rem; color:var(--text-muted);">
        <div style="font-size:2rem; margin-bottom:.5rem;">👤</div>
        <p>No hay terceros registrados aún.</p>
        <RouterLink to="/terceros/new" class="btn btn-primary" style="margin-top:.75rem;">
          Registrar primer tercero
        </RouterLink>
      </div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Nombre / Razón social</th>
              <th>Tipo ID</th>
              <th>Número</th>
              <th>Email</th>
              <th>Teléfono</th>
              <th>Cuentas emitidas</th>
              <th>Acciones</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="t in terceros" :key="t.id">
              <td><strong>{{ t.full_name }}</strong></td>
              <td><span class="badge" style="background:#f3f4f6; color:#374151;">{{ t.id_type }}</span></td>
              <td><code style="font-size:.85rem;">{{ t.id_number }}</code></td>
              <td style="color:var(--text-muted);">{{ t.email || '—' }}</td>
              <td style="color:var(--text-muted);">{{ t.phone || '—' }}</td>
              <td>
                <span class="badge badge-pendiente">
                  ver cuentas
                </span>
              </td>
              <td>
                <div style="display:flex; gap:.4rem;">
                  <RouterLink :to="`/terceros/${t.id}`" class="btn btn-sm btn-outline">Editar</RouterLink>
                  <RouterLink :to="`/accounts?tercero_id=${t.id}`" class="btn btn-sm btn-outline">
                    Ver cuentas
                  </RouterLink>
                </div>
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
import { RouterLink } from 'vue-router'
import { tercerosApi } from '@/api'

const terceros = ref<any[]>([])
const loading  = ref(true)

onMounted(async () => {
  try {
    const { data } = await tercerosApi.list()
    terceros.value = data
  } finally {
    loading.value = false
  }
})
</script>
