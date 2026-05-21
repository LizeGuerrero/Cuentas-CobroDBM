<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <div>
        <h1>Cuentas de cobro</h1>
        <p style="color:var(--text-muted); font-size:.875rem; margin-top:.25rem;">
          Documentos de pago a terceros (proveedores, contratistas, acreedores)
        </p>
      </div>
      <div style="display:flex; gap:.75rem;">
        <button @click="exportCsv" class="btn btn-outline btn-sm">⬇ CSV</button>
        <RouterLink to="/accounts/new" class="btn btn-primary">+ Nueva cuenta</RouterLink>
      </div>
    </div>

    <!-- Filtros -->
    <div class="card" style="margin-bottom:1.25rem;">
      <div style="display:grid; grid-template-columns:repeat(auto-fit,minmax(150px,1fr)); gap:.75rem;">
        <div class="form-group" style="margin:0;">
          <label>Tercero</label>
          <select v-model="filters.tercero_id" @change="load">
            <option value="">Todos</option>
            <option v-for="t in terceros" :key="t.id" :value="t.id">{{ t.full_name }}</option>
          </select>
        </div>
        <div class="form-group" style="margin:0;">
          <label>Tipo de pago</label>
          <select v-model="filters.payment_type" @change="load">
            <option value="">Todos</option>
            <option value="contado">Contado</option>
            <option value="credito">Crédito</option>
          </select>
        </div>
        <div class="form-group" style="margin:0;">
          <label>Estado</label>
          <select v-model="filters.status" @change="load">
            <option value="">Todos</option>
            <option value="pendiente">Pendiente</option>
            <option value="pagada">Pagada</option>
            <option value="anulada">Anulada</option>
          </select>
        </div>
        <div class="form-group" style="margin:0;">
          <label>Buscar</label>
          <input v-model="filters.search" @input="debouncedLoad" placeholder="CC-000001" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Desde</label>
          <input type="date" v-model="filters.from_date" @change="load" />
        </div>
        <div class="form-group" style="margin:0;">
          <label>Hasta</label>
          <input type="date" v-model="filters.to_date" @change="load" />
        </div>
        <div style="display:flex; align-items:flex-end;">
          <button @click="clearFilters" class="btn btn-outline btn-sm">Limpiar</button>
        </div>
      </div>
    </div>

    <!-- Modal: registrar pago de crédito -->
    <div v-if="pagoModal.show"
         style="position:fixed;inset:0;background:rgba(0,0,0,.45);
                display:flex;align-items:center;justify-content:center;z-index:999;">
      <div class="card" style="width:400px;max-width:95vw;">
        <h2 style="margin-bottom:1rem;">💳 Registrar pago</h2>
        <p style="font-size:.875rem;color:var(--text-muted);margin-bottom:1rem;">
          <strong>{{ pagoModal.consecutive }}</strong> —
          <strong style="color:var(--success);">{{ formatCOP(pagoModal.amount) }}</strong>
        </p>
        <div v-if="pagoModal.error" class="alert alert-error" style="margin-bottom:.75rem;">
          {{ pagoModal.error }}
        </div>
        <div class="form-group">
          <label>Forma de pago *</label>
          <select v-model="pagoModal.payment_method_id">
            <option value="">— Seleccionar —</option>
            <option v-for="m in paymentMethods" :key="m.id" :value="m.id">{{ m.name }}</option>
          </select>
        </div>
        <div class="form-group">
          <label>Fecha de pago *</label>
          <input type="date" v-model="pagoModal.paid_date" />
        </div>
        <div class="form-group">
          <label>Notas</label>
          <input v-model="pagoModal.notes" placeholder="Ref. transferencia, cheque #, etc." />
        </div>
        <div style="display:flex;gap:.75rem;margin-top:.5rem;">
          <button @click="confirmarPago" class="btn btn-primary"
                  :disabled="pagoModal.loading" style="flex:1;">
            {{ pagoModal.loading ? 'Procesando...' : '✅ Confirmar pago' }}
          </button>
          <button @click="pagoModal.show=false" class="btn btn-outline">Cancelar</button>
        </div>
      </div>
    </div>

    <!-- Modal: anular -->
    <div v-if="anularModal.show"
         style="position:fixed;inset:0;background:rgba(0,0,0,.45);
                display:flex;align-items:center;justify-content:center;z-index:999;">
      <div class="card" style="width:380px;max-width:95vw;">
        <h2 style="margin-bottom:.75rem;">🚫 Anular cuenta</h2>
        <p style="font-size:.875rem;color:var(--text-muted);margin-bottom:1rem;">
          <strong>{{ anularModal.consecutive }}</strong> — Quedará anulada pero permanecerá
          en el sistema para auditoría.
        </p>
        <div class="form-group">
          <label>Motivo de anulación *</label>
          <textarea v-model="anularModal.notes" rows="2"
                    placeholder="Ej: Error en el valor, documento duplicado..."></textarea>
        </div>
        <div style="display:flex;gap:.75rem;margin-top:.5rem;">
          <button @click="confirmarAnular" class="btn btn-primary"
                  :disabled="anularModal.loading"
                  style="flex:1;background:#b45309;border-color:#b45309;">
            {{ anularModal.loading ? 'Anulando...' : '🚫 Confirmar anulación' }}
          </button>
          <button @click="anularModal.show=false" class="btn btn-outline">Cancelar</button>
        </div>
      </div>
    </div>

    <!-- Tabla -->
    <div class="card">
      <div v-if="loading" style="text-align:center;padding:3rem;color:var(--text-muted);">
        Cargando...
      </div>
      <div v-else-if="accounts.length===0"
           style="text-align:center;padding:3rem;color:var(--text-muted);">
        No hay cuentas con los filtros aplicados
      </div>
      <div v-else class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Consecutivo</th>
              <th>Fecha</th>
              <th>Tercero</th>
              <th>Concepto</th>
              <th>Valor</th>
              <th>Estado</th>
              <th>Acciones</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="a in accounts" :key="a.id"
                :style="a.status==='anulada' ? 'opacity:.5;' : ''">
              <td><strong>{{ a.consecutive }}</strong></td>
              <td style="font-size:.85rem;">{{ formatDate(a.issue_date) }}</td>
              <td style="font-size:.875rem;">{{ terceroName(a.tercero_id) }}</td>
              <td style="max-width:160px;overflow:hidden;text-overflow:ellipsis;
                         white-space:nowrap;font-size:.85rem;">{{ a.concept }}</td>
              <td style="font-weight:600;white-space:nowrap;">
                {{ formatCOP(parseFloat(a.amount)) }}
              </td>
              <td>
                <div style="display:flex;flex-direction:column;gap:.2rem;min-width:90px;">
                  <span :class="'badge badge-'+a.status">{{ a.status }}</span>
                  <span v-if="a.payment_type==='credito' && a.status==='pendiente' && a.due_date"
                        :style="`font-size:.7rem;padding:.1rem .35rem;border-radius:8px;
                                 font-weight:600;width:fit-content;
                                 background:${dueColor(a.due_date)}18;
                                 color:${dueColor(a.due_date)};`">
                    {{ dueLabel(a.due_date) }}
                  </span>
                  <span v-else-if="a.payment_type==='credito' && a.status==='pagada' && a.paid_date"
                        style="font-size:.7rem;color:var(--text-muted);">
                    Pagado {{ formatDate(a.paid_date) }}
                  </span>
                </div>
              </td>
              <td>
                <div style="display:flex;gap:.25rem;flex-wrap:wrap;">
                  <RouterLink :to="`/accounts/${a.id}`" class="btn btn-sm btn-outline" title="Ver">
                    👁
                  </RouterLink>
                  <button v-if="a.status==='pendiente' && a.payment_type==='credito'"
                          @click="abrirPago(a)" class="btn btn-sm"
                          style="background:var(--success);color:#fff;border-color:var(--success);"
                          title="Registrar pago">💳</button>
                  <RouterLink v-if="a.status==='pendiente'"
                              :to="`/accounts/${a.id}/edit`"
                              class="btn btn-sm btn-outline" title="Editar">✏️</RouterLink>
                  <button v-if="a.status!=='anulada'"
                          @click="abrirAnular(a)" class="btn btn-sm btn-outline"
                          style="color:#b45309;border-color:#b45309;" title="Anular">🚫</button>
                  <button v-if="a.status==='pendiente'"
                          @click="deleteAccount(a.id, a.consecutive)"
                          class="btn btn-sm btn-outline"
                          style="color:var(--danger);border-color:var(--danger);"
                          title="Eliminar permanentemente">🗑️</button>
                  <button @click="downloadDoc(a.id,'pdf')"
                          class="btn btn-sm btn-outline" title="PDF">📄</button>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <div style="display:flex;justify-content:space-between;align-items:center;margin-top:1rem;">
        <span style="font-size:.8rem;color:var(--text-muted);">
          Página {{ page }} · {{ accounts.length }} registros
        </span>
        <div style="display:flex;gap:.5rem;">
          <button @click="prevPage" :disabled="page<=1" class="btn btn-sm btn-outline">← Ant.</button>
          <button @click="nextPage" :disabled="accounts.length<perPage" class="btn btn-sm btn-outline">Sig. →</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import { accountsApi, tercerosApi, paymentMethodsApi } from '@/api'

const route  = useRoute()
const accounts = ref<any[]>([])
const terceros  = ref<any[]>([])
const paymentMethods = ref<any[]>([])
const loading  = ref(false)
const page     = ref(1)
const perPage  = 20
let searchTimer: any = null

const filters = ref({ status:'', doc_type:'', from_date:'', to_date:'',
                       tercero_id:'', search:'', payment_type:'' })

const pagoModal = ref({
  show:false, loading:false, error:'', id:'', consecutive:'', amount:0,
  payment_method_id:'', paid_date:new Date().toISOString().slice(0,10), notes:''
})
const anularModal = ref({ show:false, loading:false, id:'', consecutive:'', notes:'' })

onMounted(async () => {
  if (route.query.status)       filters.value.status       = route.query.status as string
  if (route.query.payment_type) filters.value.payment_type = route.query.payment_type as string
  if (route.query.tercero_id)   filters.value.tercero_id   = route.query.tercero_id as string
  const [tRes, pmRes] = await Promise.all([tercerosApi.list(), paymentMethodsApi.list()])
  terceros.value       = tRes.data
  paymentMethods.value = pmRes.data
  await load()
})

async function load() {
  loading.value = true
  try {
    const params: any = { page: page.value, per_page: perPage }
    if (filters.value.status)       params.status       = filters.value.status
    if (filters.value.from_date)    params.from_date    = filters.value.from_date
    if (filters.value.to_date)      params.to_date      = filters.value.to_date
    if (filters.value.tercero_id)   params.tercero_id   = filters.value.tercero_id
    if (filters.value.search)       params.search       = filters.value.search
    if (filters.value.payment_type) params.payment_type = filters.value.payment_type
    const { data } = await accountsApi.list(params)
    accounts.value = data
  } finally { loading.value = false }
}

function debouncedLoad() { clearTimeout(searchTimer); searchTimer = setTimeout(load, 400) }
function terceroName(id: string) { return terceros.value.find(t => t.id===id)?.full_name || '—' }
function formatCOP(v: number) {
  return new Intl.NumberFormat('es-CO',{style:'currency',currency:'COP',maximumFractionDigits:0}).format(v)
}
function formatDate(d: string) {
  if (!d) return ''
  const [y,m,day] = d.split('T')[0].split('-')
  return `${parseInt(day)}/${parseInt(m)}/${y.slice(2)}`
}
function dueColor(due: string) {
  const diff = Math.ceil((new Date(due+'T00:00:00').getTime()-Date.now())/86400000)
  return diff < 0 ? '#dc2626' : diff <= 5 ? '#d97706' : '#059669'
}
function dueLabel(due: string) {
  const diff = Math.ceil((new Date(due+'T00:00:00').getTime()-Date.now())/86400000)
  if (diff < 0)   return `Venció hace ${Math.abs(diff)}d`
  if (diff === 0) return '⚠ Vence hoy'
  if (diff === 1) return '⚠ Mañana'
  return `${diff} días`
}

function abrirPago(a: any) {
  pagoModal.value = { show:true, loading:false, error:'', id:a.id,
    consecutive:a.consecutive, amount:parseFloat(a.amount),
    payment_method_id:'', paid_date:new Date().toISOString().slice(0,10), notes:'' }
}
async function confirmarPago() {
  if (!pagoModal.value.payment_method_id) { pagoModal.value.error='Selecciona la forma de pago'; return }
  pagoModal.value.loading=true; pagoModal.value.error=''
  try {
    await accountsApi.changeStatus(pagoModal.value.id, {
      status:'pagada', payment_method_id:pagoModal.value.payment_method_id,
      paid_date:pagoModal.value.paid_date, notes:pagoModal.value.notes||undefined,
    })
    pagoModal.value.show=false; await load()
  } catch(e:any) { pagoModal.value.error=e.response?.data?.error||'Error al registrar el pago' }
  finally { pagoModal.value.loading=false }
}

function abrirAnular(a: any) {
  anularModal.value = { show:true, loading:false, id:a.id, consecutive:a.consecutive, notes:'' }
}
async function confirmarAnular() {
  if (!anularModal.value.notes?.trim()) { alert('Ingresa el motivo de anulación'); return }
  anularModal.value.loading=true
  try {
    await accountsApi.changeStatus(anularModal.value.id, {
      status:'anulada', notes:anularModal.value.notes
    })
    anularModal.value.show=false; await load()
  } catch(e:any) { alert(e.response?.data?.error||'Error al anular') }
  finally { anularModal.value.loading=false }
}

async function deleteAccount(id: string, consecutive: string) {
  if (!confirm(`¿Eliminar ${consecutive} permanentemente? No se puede deshacer.`)) return
  try { await accountsApi.delete(id); await load() }
  catch(e:any) { alert(e.response?.data?.error||'Error al eliminar') }
}

async function downloadDoc(id: string, format: string) {
  const { data } = await accountsApi.download(id, format)
  const blob = new Blob([data],{type:'application/pdf'})
  const url  = URL.createObjectURL(blob)
  const a    = document.createElement('a')
  a.href=url; a.download=`cuenta.${format}`; a.click(); URL.revokeObjectURL(url)
}
async function exportCsv() {
  const { data } = await accountsApi.exportCsv()
  const blob = new Blob([data],{type:'text/csv'})
  const url  = URL.createObjectURL(blob)
  const a    = document.createElement('a')
  a.href=url; a.download='cuentas_de_cobro.csv'; a.click(); URL.revokeObjectURL(url)
}

function clearFilters() {
  filters.value={status:'',doc_type:'',from_date:'',to_date:'',tercero_id:'',search:'',payment_type:''}
  page.value=1; load()
}
function prevPage() { if(page.value>1){page.value--;load()} }
function nextPage() { page.value++;load() }
</script>
