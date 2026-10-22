package dev.studydesk.app.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.ConfirmDialog
import dev.studydesk.app.ui.DateField
import dev.studydesk.app.ui.EmptyState
import dev.studydesk.app.ui.Field
import dev.studydesk.app.ui.Figure
import dev.studydesk.app.ui.FormSheet
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.IconAction
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.ListCard
import dev.studydesk.app.ui.ListRow
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PickerField
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.ProgressBar
import dev.studydesk.app.ui.SectionTitle
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import dev.studydesk.core.CategoryRecord
import dev.studydesk.core.EntryRecord
import dev.studydesk.core.TotalRecord
import java.time.LocalDate
import java.time.YearMonth
import java.time.format.DateTimeFormatter

private val MonthTitle = DateTimeFormatter.ofPattern("MMMM yyyy")
private val EntryDay = DateTimeFormatter.ofPattern("d MMM")

@Composable
fun SpendingScreen(data: AppData, actions: Actions, exportCsv: () -> Unit) {
    var editing by remember { mutableStateOf<EntryRecord?>(null) }
    var categoriesOpen by remember { mutableStateOf(false) }
    val month = data.month

    PageHeader("Spending", month.format(MonthTitle)) {
        IconAction(Icons.Left, "Previous month", { actions.showMonth(month.minusMonths(1)) })
        IconAction(Icons.Right, "Next month", { actions.showMonth(month.plusMonths(1)) })
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        PillButton("Expense", {
            editing = EntryRecord(null, 0, data.categories.firstOrNull()?.id ?: 0, "", LocalDate.now().toString())
        }, small = true, icon = Icons.Plus)
        PillButton("Categories", { categoriesOpen = true }, style = ButtonStyle.Secondary, small = true)
        PillButton("Export CSV", exportCsv, style = ButtonStyle.Secondary, small = true)
        if (month != YearMonth.now()) {
            PillButton("This month", { actions.showMonth(YearMonth.now()) }, style = ButtonStyle.Ghost, small = true)
        }
    }
    Spacer(Modifier.height(Gap))
    Summary(data.totals)
    Spacer(Modifier.height(12.dp))

    SectionTitle("Budgets")
    if (data.totals.isEmpty()) {
        Card { EmptyState("No categories yet", "Add a category to start tracking.") }
    } else {
        Card {
            data.totals.forEachIndexed { index, total ->
                if (index > 0) Spacer(Modifier.height(12.dp))
                Row {
                    Text(total.name, style = Type.body, color = palette.ink, modifier = Modifier.weight(1f))
                    Text(
                        total.budgetCents?.let { "${Format.cents(total.spentCents)} of ${Format.cents(it)}" }
                            ?: "${Format.cents(total.spentCents)} · no budget",
                        style = Type.caption,
                        color = palette.inkSoft,
                    )
                }
                total.budgetCents?.takeIf { it > 0 }?.let { budget ->
                    Spacer(Modifier.height(6.dp))
                    val over = total.spentCents > budget
                    ProgressBar(total.spentCents.toFloat() / budget, if (over) palette.danger else palette.accent)
                }
            }
        }
    }
    Spacer(Modifier.height(Gap))

    SectionTitle("Expenses")
    if (data.entries.isEmpty()) {
        Card { EmptyState("Nothing spent yet", "Add an expense to see it here.") }
    } else {
        ListCard {
            data.entries.forEach { entry ->
                val category = data.categories.firstOrNull { it.id == entry.categoryId }?.name ?: "—"
                ListRow({ editing = entry }) {
                    Text(Format.day(entry.day).format(EntryDay), style = Type.mono, color = palette.inkSoft, modifier = Modifier.width(52.dp))
                    Column(Modifier.weight(1f)) {
                        Text(entry.note.ifEmpty { "Expense" }, style = Type.body, color = palette.ink)
                        Text(category, style = Type.caption, color = palette.inkSoft)
                    }
                    Text(Format.cents(entry.cents), style = Type.mono.copy(fontSize = Type.body.fontSize), color = palette.ink)
                    IconAction(Icons.Trash, "Delete", { entry.id?.let(actions::deleteEntry) })
                }
            }
        }
    }
    Spacer(Modifier.height(Gap))

    editing?.let { entry -> ExpenseSheet(entry, data.categories, actions) { editing = null } }
    if (categoriesOpen) CategoriesSheet(data.categories, actions) { categoriesOpen = false }
}

@Composable
private fun Summary(totals: List<TotalRecord>) {
    val spent = totals.sumOf { it.spentCents }
    val budgeted = totals.sumOf { it.budgetCents ?: 0 }
    Card {
        Row {
            Figure("Spent", Format.cents(spent), Modifier.weight(1f))
            if (budgeted > 0) {
                val left = budgeted - spent
                Figure("Left", Format.cents(left), Modifier.weight(1f), if (left < 0) palette.danger else palette.ink)
            }
        }
        if (totals.any { it.spentCents > 0 }) {
            Spacer(Modifier.height(Gap))
            CategoryColumns(totals)
        }
    }
}

/** Spending per category as rounded columns; over budget in red. */
@Composable
private fun CategoryColumns(totals: List<TotalRecord>) {
    val most = totals.maxOf { it.spentCents }.coerceAtLeast(1)
    val accent = palette.accent
    val danger = palette.danger
    val line = palette.outline
    Canvas(Modifier.fillMaxWidth().height(110.dp)) {
        val slot = size.width / totals.size
        val barWidth = (slot * 0.5f).coerceAtMost(40.dp.toPx())
        totals.forEachIndexed { index, total ->
            val centre = slot * (index + 0.5f)
            val height = (size.height - 8.dp.toPx()) * total.spentCents / most
            val over = total.budgetCents?.let { it in 1 until total.spentCents } ?: false
            if (height > 0.5f) {
                drawRoundRect(
                    if (over) danger else accent,
                    Offset(centre - barWidth / 2, size.height - height),
                    Size(barWidth, height),
                    CornerRadius(6.dp.toPx()),
                )
            }
            drawLine(line, Offset(centre - slot / 2 + 4, size.height), Offset(centre + slot / 2 - 4, size.height), 1.dp.toPx())
        }
    }
    Row(Modifier.fillMaxWidth().padding(top = 6.dp)) {
        totals.forEach { total ->
            Text(total.name, style = Type.caption, color = palette.inkSoft, textAlign = TextAlign.Center, maxLines = 1, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
private fun ExpenseSheet(initial: EntryRecord, categories: List<CategoryRecord>, actions: Actions, close: () -> Unit) {
    var amount by remember { mutableStateOf(if (initial.id == null) "" else Format.cents(initial.cents).removePrefix("€")) }
    var categoryId by remember { mutableStateOf(initial.categoryId) }
    var day by remember { mutableStateOf(Format.day(initial.day)) }
    var note by remember { mutableStateOf(initial.note) }
    var error by remember { mutableStateOf<String?>(null) }
    var pickOpen by remember { mutableStateOf(false) }
    FormSheet(
        title = if (initial.id == null) "New expense" else "Edit expense",
        saveLabel = if (initial.id == null) "Add expense" else "Save",
        error = error,
        onSave = {
            val cents = Format.parseCents(amount)
            when {
                cents == null -> error = "The amount looks like 12.50"
                categories.none { it.id == categoryId } -> error = "Add a category first"
                else -> actions.saveEntry(initial.copy(cents = cents, categoryId = categoryId, day = day.toString(), note = note)) { failure ->
                    if (failure == null) close() else error = failure
                }
            }
        },
        onDismiss = close,
    ) {
        Field(
            amount,
            { amount = it },
            "€0.00",
            Modifier.fillMaxWidth(),
            textStyle = Type.figure,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            minHeight = 56.dp,
        )
        Column {
            PickerField(categories.firstOrNull { it.id == categoryId }?.name ?: "Add a category first", { pickOpen = true }, Modifier.fillMaxWidth())
            DropdownMenu(pickOpen, { pickOpen = false }, containerColor = palette.surface) {
                categories.forEach { category ->
                    DropdownMenuItem({ Text(category.name, style = Type.body) }, { categoryId = category.id; pickOpen = false })
                }
            }
        }
        DateField(day, { day = it }, Modifier.fillMaxWidth())
        Field(note, { note = it }, "Note (optional)", Modifier.fillMaxWidth())
    }
}

@Composable
private fun CategoriesSheet(categories: List<CategoryRecord>, actions: Actions, close: () -> Unit) {
    var name by remember { mutableStateOf("") }
    var pending by remember { mutableStateOf<Pair<CategoryRecord, Long>?>(null) }
    val budgets = remember { mutableStateOf(categories.associate { it.id to (it.budgetCents?.let { cents -> Format.cents(cents).removePrefix("€") } ?: "") }) }
    FormSheet("Categories", "Done", null, close, close) {
        categories.forEach { category ->
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(category.name, style = Type.body, color = palette.ink, modifier = Modifier.weight(1f))
                Field(
                    budgets.value[category.id].orEmpty(),
                    { budgets.value = budgets.value + (category.id to it) },
                    "Budget",
                    Modifier.width(96.dp),
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                )
                PillButton("Set", {
                    val text = budgets.value[category.id].orEmpty()
                    actions.setBudget(category.id, if (text.isBlank()) null else Format.parseCents(text))
                }, style = ButtonStyle.Secondary, small = true)
                IconAction(Icons.Trash, "Delete", {
                    actions.countEntries(category.id) { count -> pending = category to count }
                })
            }
        }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Field(name, { name = it }, "New category", Modifier.weight(1f))
            PillButton("Add", { if (name.isNotBlank()) { actions.addCategory(name); name = "" } }, small = true)
        }
    }
    pending?.let { (category, count) ->
        ConfirmDialog(
            "Delete ${category.name}?",
            when (count) {
                0L -> "It has no expenses."
                1L -> "Its 1 expense is deleted with it."
                else -> "Its $count expenses are deleted with it."
            },
            "Delete",
            { actions.deleteCategory(category.id); pending = null },
            { pending = null },
        )
    }
}
