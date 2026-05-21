<template>
  <div style="max-width:860px;">
    <div style="display:flex; align-items:center; gap:1rem; margin-bottom:1.5rem;">
      <RouterLink to="/accounts" class="btn btn-outline btn-sm">← Volver</RouterLink>
      <h1>Nueva cuenta de cobro</h1>
    </div>

    <div v-if="error" class="alert alert-error" style="margin-bottom:1rem;">
      <strong>Error:</strong> {{ error }}
    </div>

    <div class="card">
      <form @submit.prevent="handleCreate">

        <!-- 1. Tercero -->
        <h3 style="margin-bottom:.75rem; padding-bottom:.4rem; border-bottom:1px solid var(--border);">
          1. Tercero — quien recibe el pago
        </h3>
        <div style="display:grid; grid-template-columns:1fr auto; gap:.75rem; align-items:end; margin-bottom:1.25rem;">
          <div class="form-group" style="margin:0;">
            <label>Proveedor / Acreedor / Contratista *</label>
            <select v-model="form.tercero_id" required @change="onTerceroChange">
              <option value="">Seleccionar tercero...</option>
              <option v-for="t in terceros" :key="t.id" :value="t.id">
                {{ t.full_name }} — {{ t.id_type }} {{ t.id_number }}
              </option>
            </select>
          </div>
          <RouterLink to="/terceros/new" class="btn btn-outline btn-sm">+ Nuevo</RouterLink>
        </div>

        <!-- 2. Tipo y fecha -->
        <h3 style="margin-bottom:.75rem; padding-bottom:.4rem; border-bottom:1px solid var(--border);">
          2. Datos del documento
        </h3>
        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem; margin-bottom:1rem;">
          <div class="form-group" style="margin:0;">
            <label>Tipo de cuenta *</label>
            <select v-model="form.doc_type" required @change="onDocTypeChange">
              <option value="honorarios">Honorarios profesionales</option>
              <option value="servicios">Prestación de servicios</option>
              <option value="bienes">Compra de bienes</option>
              <option value="arrendamientos">Arrendamiento</option>
            </select>
          </div>
          <div class="form-group" style="margin:0;">
            <label>Fecha</label>
            <input type="date" v-model="form.issue_date" />
          </div>
        </div>

        <!-- 3. Ítems vs concepto único -->
        <h3 style="margin-bottom:.75rem; padding-bottom:.4rem; border-bottom:1px solid var(--border);">
          3. Conceptos
        </h3>
        <div style="display:flex; gap:.75rem; margin-bottom:1rem;">
          <button type="button" @click="useItems = false"
                  class="btn btn-sm" :class="!useItems ? 'btn-primary' : 'btn-outline'">
            Concepto único
          </button>
          <button type="button" @click="useItems = true"
                  class="btn btn-sm" :class="useItems ? 'btn-primary' : 'btn-outline'">
            Múltiples ítems
          </button>
        </div>

        <!-- Concepto único -->
        <div v-if="!useItems">
          <div class="form-group">
            <label>Concepto / descripción *</label>
            <textarea v-model="form.concept" required rows="3"
                      placeholder="Ej: Prestación de servicios de diseño gráfico..."></textarea>
          </div>
          <div class="form-group">
            <label>Valor total (COP) *</label>
            <input type="number" v-model.number="form.amount" required min="1"
                   @input="calcRetencion" placeholder="750000" />
          </div>
        </div>

        <!-- Múltiples ítems -->
        <div v-else>
          <div style="border:1px solid var(--border); border-radius:var(--radius); overflow:hidden; margin-bottom:.75rem;">
            <table style="width:100%; border-collapse:collapse;">
              <thead>
                <tr style="background:#f8f9fb;">
                  <th style="padding:.5rem .75rem; text-align:left; font-size:.8rem;">Descripción</th>
                  <th style="padding:.5rem .5rem; text-align:center; font-size:.8rem; width:60px;">Cant.</th>
                  <th style="padding:.5rem .5rem; text-align:right; font-size:.8rem; width:120px;">Valor unit.</th>
                  <th style="padding:.5rem .5rem; text-align:right; font-size:.8rem; width:120px;">Subtotal</th>
                  <th style="width:32px;"></th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="(item, i) in form.items" :key="i"
                    style="border-top:1px solid var(--border);">
                  <td style="padding:.4rem .75rem;">
                    <input v-model="item.description" required
                           style="width:100%; border:none; background:transparent; font-size:.875rem;"
                           placeholder="Descripción del ítem" />
                  </td>
                  <td style="padding:.4rem .5rem;">
                    <input type="number" v-model.number="item.quantity" min="0.01" step="0.01"
                           @input="calcItemSubtotal(item); calcRetencion()"
                           style="width:100%; border:none; background:transparent;
                                  font-size:.875rem; text-align:center;" />
                  </td>
                  <td style="padding:.4rem .5rem;">
                    <input type="number" v-model.number="item.unit_price" min="0" step="100"
                           @input="calcItemSubtotal(item); calcRetencion()"
                           style="width:100%; border:none; background:transparent;
                                  font-size:.875rem; text-align:right;"
                           placeholder="0" />
                  </td>
                  <td style="padding:.4rem .5rem; text-align:right; font-size:.875rem; color:var(--text-muted);">
                    {{ formatCOP(item.subtotal || 0) }}
                  </td>
                  <td style="padding:.4rem .25rem; text-align:center;">
                    <button type="button" @click="removeItem(i)"
                            style="background:none; border:none; cursor:pointer;
                                   color:var(--danger); font-size:1rem;">✕</button>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
          <button type="button" @click="addItem" class="btn btn-outline btn-sm">+ Agregar ítem</button>

          <!-- Totales -->
          <div style="margin-top:.75rem; padding:.75rem; background:#f8f9fb;
                      border-radius:var(--radius); font-size:.875rem;">
            <div style="display:flex; justify-content:space-between; margin-bottom:.25rem;">
              <span>Sub total:</span>
              <strong>{{ formatCOP(subtotalCalculado) }}</strong>
            </div>
            <div v-if="form.retencion_pct > 0"
                 style="display:flex; justify-content:space-between; margin-bottom:.25rem; color:var(--danger);">
              <span>Retención ({{ form.retencion_pct }}%):</span>
              <span>- {{ formatCOP(retencionCalculada) }}</span>
            </div>
            <div style="display:flex; justify-content:space-between; font-weight:700;
                        border-top:1px solid var(--border); padding-top:.25rem; margin-top:.25rem;">
              <span>TOTAL:</span>
              <span>{{ formatCOP(totalCalculado) }}</span>
            </div>
          </div>
        </div>

        <!-- 4. Retención en la fuente -->
        <h3 style="margin:.75rem 0 .5rem; padding-bottom:.4rem; border-bottom:1px solid var(--border);">
          4. Retención en la fuente
        </h3>
        <div style="margin-bottom:1rem;">
          <div v-if="terceroRegimen === 'simplificado'"
               style="padding:.6rem .8rem; background:#f0fdf4; border:1px solid #bbf7d0;
                      border-radius:var(--radius); font-size:.85rem; color:#065f46;">
            ✓ El tercero es <strong>Régimen Simplificado</strong> — No aplica retención
          </div>
          <div v-else>
            <label style="font-size:.875rem; font-weight:500;">Tarifa de retención</label>
            <select v-model="form.retencion_tarifa_id" @change="onTarifaChange"
                    style="margin-top:.35rem; display:block; width:100%;">
              <option value="">— Sin retención (0%) —</option>
              <option v-for="t in tarifas" :key="t.id" :value="t.id">
                {{ t.descripcion }} ({{ t.porcentaje }}%)
              </option>
            </select>
            <div v-if="form.retencion_pct > 0"
                 style="margin-top:.5rem; font-size:.85rem; color:var(--text-muted);">
              Se retendrán: <strong style="color:var(--danger);">{{ formatCOP(retencionCalculada) }}</strong>
              ({{ form.retencion_pct }}% sobre {{ formatCOP(subtotalCalculado) }})
            </div>
          </div>
        </div>

        <!-- 5. Forma de pago -->
        <h3 style="margin:.75rem 0 .5rem; padding-bottom:.4rem; border-bottom:1px solid var(--border);">
          5. Forma de pago
        </h3>
        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem; margin-bottom:1rem;">
          <div class="form-group" style="margin:0;">
            <label>Tipo de pago *</label>
            <select v-model="form.payment_type">
              <option value="contado">Contado (se registra como pagada)</option>
              <option value="credito">Crédito (pendiente de pago)</option>
            </select>
            <small v-if="form.payment_type === 'contado'"
                   style="color:var(--success); display:block; margin-top:.25rem;">
              ✓ La cuenta quedará como <strong>Pagada</strong> inmediatamente
            </small>
            <small v-else style="color:var(--warning); display:block; margin-top:.25rem;">
              ⏳ La cuenta quedará como <strong>Pendiente</strong> hasta que se marque pagada
            </small>
          </div>
          <div class="form-group" style="margin:0;">
            <label>Forma de pago</label>
            <select v-model="form.payment_method_id">
              <option value="">— Seleccionar —</option>
              <option v-for="m in paymentMethods" :key="m.id" :value="m.id">
                {{ m.name }}
              </option>
            </select>
          </div>
          <div v-if="form.payment_type === 'credito'" class="form-group" style="margin:0;">
            <label>Fecha de vencimiento</label>
            <input type="date" v-model="form.due_date" />
          </div>
        </div>

        <!-- Notas -->
        <div class="form-group">
          <label>Notas internas (no aparecen en el documento)</label>
          <textarea v-model="form.notes" rows="2" placeholder="Observaciones internas..."></textarea>
        </div>

        <div style="display:flex; gap:.75rem; margin-top:.5rem;">
          <button type="submit" class="btn btn-primary" :disabled="loading">
            {{ loading ? 'Guardando...' : '💾 Crear cuenta de cobro' }}
          </button>
          <RouterLink to="/accounts" class="btn btn-outline">Cancelar</RouterLink>
        </div>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRouter, RouterLink } from 'vue-router'
import { accountsApi, tercerosApi, paymentMethodsApi } from '@/api'
import api from '@/api/client'

const router = useRouter()
const error  = ref('')
const loading = ref(false)
const useItems = ref(false)

const terceros      = ref<any[]>([])
const paymentMethods = ref<any[]>([])
const tarifas       = ref<any[]>([])
const terceroRegimen = ref('simplificado')

const form = ref({
  tercero_id:          '',
  doc_type:            'honorarios',
  issue_date:          new Date().toISOString().slice(0, 10),
  concept:             '',
  amount:              0,
  items:               [{ description: '', quantity: 1, unit_price: 0, subtotal: 0 }],
  retencion_tarifa_id: '',
  retencion_pct:       0,
  payment_type:        'contado',
  payment_method_id:   '',
  due_date:            '',
  notes:               '',
})

const subtotalCalculado = computed(() => {
  if (useItems.value) {
    return form.value.items.reduce((s, i) => s + (i.subtotal || 0), 0)
  }
  return form.value.amount || 0
})
const retencionCalculada = computed(() =>
  Math.round(subtotalCalculado.value * form.value.retencion_pct / 100 * 100) / 100
)
const totalCalculado = computed(() =>
  subtotalCalculado.value - retencionCalculada.value
)

onMounted(async () => {
  const [t, m] = await Promise.all([
    tercerosApi.list(),
    paymentMethodsApi.list(),
  ])
  terceros.value      = t.data
  paymentMethods.value = m.data
  await loadTarifas()
})

async function loadTarifas() {
  try {
    const { data } = await api.get(`/retencion/tarifas?doc_type=${form.value.doc_type}`)
    tarifas.value = Array.isArray(data) ? data : []
  } catch {
    tarifas.value = []
  }
}

async function onDocTypeChange() {
  form.value.retencion_tarifa_id = ''
  form.value.retencion_pct = 0
  await loadTarifas()
}

function onTerceroChange() {
  const t = terceros.value.find((t: any) => t.id === form.value.tercero_id)
  terceroRegimen.value = t?.regimen || 'simplificado'
  if (terceroRegimen.value === 'simplificado') {
    form.value.retencion_tarifa_id = ''
    form.value.retencion_pct = 0
  }
}

function onTarifaChange() {
  const tarifa = tarifas.value.find((t: any) => t.id === form.value.retencion_tarifa_id)
  form.value.retencion_pct = tarifa ? parseFloat(tarifa.porcentaje) : 0
}

function calcItemSubtotal(item: any) {
  item.subtotal = (item.quantity || 0) * (item.unit_price || 0)
}
function calcRetencion() { /* reactivo */ }
function addItem() {
  form.value.items.push({ description: '', quantity: 1, unit_price: 0, subtotal: 0 })
}
function removeItem(i: number) {
  if (form.value.items.length > 1) form.value.items.splice(i, 1)
}
function formatCOP(v: number): string {
  return new Intl.NumberFormat('es-CO', {
    style: 'currency', currency: 'COP', maximumFractionDigits: 0
  }).format(v)
}

async function handleCreate() {
  error.value = ''
  if (!form.value.tercero_id) { error.value = 'Selecciona el tercero'; return }

  const payload: any = {
    tercero_id:          form.value.tercero_id,
    doc_type:            form.value.doc_type,
    issue_date:          form.value.issue_date,
    payment_type:        form.value.payment_type,
    payment_method_id:   form.value.payment_method_id || undefined,
    due_date:            form.value.due_date || undefined,
    notes:               form.value.notes || undefined,
    retencion_pct:       form.value.retencion_pct || undefined,
    retencion_tarifa_id: form.value.retencion_tarifa_id || undefined,
  }

  if (useItems.value) {
    if (form.value.items.some(i => !i.description || !i.unit_price)) {
      error.value = 'Completa todos los ítems'
      return
    }
    payload.items = form.value.items.map(i => ({
      description: i.description,
      quantity:    i.quantity,
      unit_price:  i.unit_price,
    }))
  } else {
    if (!form.value.concept?.trim()) { error.value = 'El concepto es obligatorio'; return }
    if (!form.value.amount || form.value.amount <= 0) { error.value = 'El valor debe ser mayor a cero'; return }
    payload.concept = form.value.concept.trim()
    payload.amount  = form.value.amount
  }

  loading.value = true
  try {
    const { data } = await accountsApi.create(payload)
    router.push(`/accounts/${data.id}`)
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Error al crear la cuenta'
  } finally {
    loading.value = false
  }
}
</script>
