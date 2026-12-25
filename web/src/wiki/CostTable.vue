<script setup lang="ts">
// One row for each price, one column for each resource, and then what it gives.
import { computed } from "vue"
import { icon } from "../pictures"
import { amount, paidIn, type Price } from "./numbers"
import WasText from "./WasText.vue"

export interface Row {
  name: string | number
  /** Nothing if it was there from the start. */
  price?: Price
  old?: Price
  /** What it gives, in the order of `gives`. */
  values?: { now: string; old?: string }[]
}

const props = defineProps<{
  /** What the rows are, such as "Level". */
  what: string
  rows: Row[]
  gives?: string[]
}>()

/** Also what only the older version costs. */
const paid = computed(() => paidIn(props.rows.flatMap(({ price, old }) => [price ?? [], old ?? []].flat())))
</script>

<template>
  <div class="scroll">
    <table>
      <thead>
        <tr>
          <th>{{ what }}</th>
          <th v-for="name in paid" :key="name"><img :src="icon(name)" alt="" />{{ name }}</th>
          <th v-for="name in gives" :key="name">{{ name }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.name">
          <th>{{ row.name }}</th>
          <td v-for="name in paid" :key="name">
            {{ amount(row.price?.cost, name) }}
            <WasText :now="amount(row.price?.cost, name)" :old="row.old && amount(row.old.cost, name)" />
          </td>
          <td v-for="(value, index) in row.values" :key="index">{{ value.now }} <WasText :now="value.now" :old="value.old" /></td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
