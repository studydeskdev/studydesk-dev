package dev.studydesk.app.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TimePicker
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter

/** Space between blocks on a page. */
val Gap = 20.dp

/** A page: its title, a line under it, actions on the right, then content. */
@Composable
fun PageHeader(title: String, subtitle: String = "", actions: @Composable RowScope.() -> Unit = {}) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(top = 8.dp, bottom = Gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, style = Type.pageTitle, color = palette.ink)
            if (subtitle.isNotEmpty()) {
                Text(subtitle, style = Type.caption.copy(fontSize = 14.sp), color = palette.inkSoft)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically, content = actions)
    }
}

/** A small heading over a group of things, with something on its right. */
@Composable
fun SectionTitle(text: String, modifier: Modifier = Modifier, trailing: @Composable RowScope.() -> Unit = {}) {
    Row(modifier.fillMaxWidth().padding(bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(text, style = Type.section, color = palette.ink, modifier = Modifier.weight(1f))
        trailing()
    }
}

/** A card: the card colour, a hairline outline, rounded 12. */
@Composable
fun Card(
    modifier: Modifier = Modifier,
    padding: PaddingValues = PaddingValues(18.dp),
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier
            .fillMaxWidth()
            .clip(Shape.card)
            .background(palette.card)
            .border(BorderStroke(1.dp, palette.outline), Shape.card)
            .padding(padding),
        content = content,
    )
}

/** A card holding a list of [ListRow]s, which bring their own padding. */
@Composable
fun ListCard(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
    Card(modifier, PaddingValues(vertical = 4.dp), content)

/** A row in a list, tappable when [onClick] is given. */
@Composable
fun ListRow(onClick: (() -> Unit)? = null, content: @Composable RowScope.() -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        content = content,
    )
}

@Composable
fun Hairline(modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth().height(1.dp).background(palette.outline))
}

enum class ButtonStyle { Primary, Accent, Secondary, Ghost, Danger }

/** A button in the Vercel manner: ink for the main action, outlined beside it. */
@Composable
fun PillButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    style: ButtonStyle = ButtonStyle.Primary,
    small: Boolean = false,
    enabled: Boolean = true,
    icon: ImageVector? = null,
) {
    val colours = palette
    val (fill, ink, border) = when (style) {
        ButtonStyle.Primary -> Triple(colours.ink, colours.background, Color.Transparent)
        ButtonStyle.Accent -> Triple(colours.accent, colours.onAccent, Color.Transparent)
        ButtonStyle.Secondary -> Triple(colours.surface, colours.ink, colours.outline)
        ButtonStyle.Ghost -> Triple(Color.Transparent, colours.inkSoft, Color.Transparent)
        ButtonStyle.Danger -> Triple(colours.danger, colours.onAccent, Color.Transparent)
    }
    val height = if (small) 32.dp else 40.dp
    Row(
        modifier = modifier
            .height(height)
            .clip(Shape.control)
            .background(if (enabled) fill else fill.copy(alpha = fill.alpha * 0.45f))
            .border(BorderStroke(1.dp, border), Shape.control)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = if (small) 12.dp else 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
    ) {
        if (icon != null) {
            Icon(icon, contentDescription = null, tint = ink, modifier = Modifier.size(if (small) 16.dp else 18.dp))
        }
        Text(
            text,
            style = Type.label.copy(fontSize = if (small) Type.caption.fontSize else Type.label.fontSize),
            color = if (enabled) ink else ink.copy(alpha = 0.45f),
            maxLines = 1,
        )
    }
}

/** A square button with an icon, for edit, delete and arrows. */
@Composable
fun IconAction(icon: ImageVector, description: String, onClick: () -> Unit, tint: Color = palette.inkSoft) {
    Box(
        modifier = Modifier.size(36.dp).clip(Shape.control).clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(icon, contentDescription = description, tint = tint, modifier = Modifier.size(20.dp))
    }
}

/** A round box to tick off, as in Apple's Reminders. */
@Composable
fun RoundCheck(checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    val fill by animateColorAsState(if (checked) palette.accent else Color.Transparent, tween(150), label = "check")
    Box(
        modifier = Modifier
            .size(26.dp)
            .clip(CircleShape)
            .clickable { onCheckedChange(!checked) }
            .padding(2.dp)
            .background(fill, CircleShape)
            .border(BorderStroke(1.5.dp, if (checked) palette.accent else palette.inkSoft), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        if (checked) {
            Icon(Icons.Check, contentDescription = "Done", tint = palette.onAccent, modifier = Modifier.size(14.dp))
        }
    }
}

/** An on/off switch in the accent colour. */
@Composable
fun Toggle(checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    Switch(
        checked = checked,
        onCheckedChange = onCheckedChange,
        colors = SwitchDefaults.colors(
            checkedTrackColor = palette.accent,
            checkedThumbColor = Color.White,
            checkedBorderColor = Color.Transparent,
            uncheckedTrackColor = palette.ink.copy(alpha = 0.16f),
            uncheckedThumbColor = Color.White,
            uncheckedBorderColor = Color.Transparent,
        ),
    )
}

/** A thin bar showing a fraction. */
@Composable
fun ProgressBar(fraction: Float, tint: Color, modifier: Modifier = Modifier) {
    val shown by animateFloatAsState(fraction.coerceIn(0f, 1f), tween(600), label = "bar")
    Box(modifier.fillMaxWidth().height(6.dp).clip(RoundedCornerShape(3.dp)).background(palette.wash)) {
        Box(Modifier.fillMaxWidth(shown).height(6.dp).clip(RoundedCornerShape(3.dp)).background(tint))
    }
}

/** A ring that fills clockwise from the top. */
@Composable
fun Ring(fraction: Float, colour: Color, size: Dp, width: Dp, content: @Composable () -> Unit = {}) {
    val shown by animateFloatAsState(fraction.coerceIn(0f, 1f), tween(700), label = "ring")
    val track = palette.wash
    Box(Modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(Modifier.size(size)) {
            val stroke = width.toPx()
            val inset = stroke / 2
            val arcSize = androidx.compose.ui.geometry.Size(this.size.width - stroke, this.size.height - stroke)
            drawArc(track, 0f, 360f, false, Offset(inset, inset), arcSize, style = Stroke(stroke))
            if (shown > 0f) {
                drawArc(colour, -90f, 360f * shown, false, Offset(inset, inset), arcSize, style = Stroke(stroke, cap = StrokeCap.Round))
            }
        }
        content()
    }
}

/** A big number with its caption. */
@Composable
fun Figure(caption: String, value: String, modifier: Modifier = Modifier, colour: Color = palette.ink) {
    Column(modifier) {
        Text(caption, style = Type.caption, color = palette.inkSoft)
        Text(value, style = Type.figure, color = colour, maxLines = 1)
    }
}

/** What a list says when there is nothing in it yet. */
@Composable
fun EmptyState(title: String, body: String) {
    Column(Modifier.fillMaxWidth().padding(vertical = 28.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(
            Modifier.size(40.dp).clip(Shape.control).background(palette.wash).border(BorderStroke(1.dp, palette.outline), Shape.control),
            contentAlignment = Alignment.Center,
        ) {
            Icon(Icons.Plus, contentDescription = null, tint = palette.inkSoft, modifier = Modifier.size(18.dp))
        }
        Spacer(Modifier.height(12.dp))
        Text(title, style = Type.section, color = palette.ink)
        Text(body, style = Type.caption, color = palette.inkSoft)
    }
}

/** Options side by side in a grey track, the chosen one raised. */
@Composable
fun Segmented(options: List<String>, selected: Int, onSelect: (Int) -> Unit, modifier: Modifier = Modifier) {
    Row(
        modifier
            .clip(Shape.control)
            .background(palette.wash)
            .padding(2.dp),
    ) {
        options.forEachIndexed { index, option ->
            val chosen = index == selected
            Box(
                Modifier
                    .weight(1f)
                    .height(32.dp)
                    .clip(RoundedCornerShape(6.dp))
                    .background(if (chosen) palette.surface else Color.Transparent)
                    .then(if (chosen) Modifier.border(BorderStroke(1.dp, palette.outline), RoundedCornerShape(6.dp)) else Modifier)
                    .clickable { onSelect(index) },
                contentAlignment = Alignment.Center,
            ) {
                Text(option, style = Type.label.copy(fontSize = Type.caption.fontSize), color = if (chosen) palette.ink else palette.inkSoft, maxLines = 1)
            }
        }
    }
}

/** A chip to filter or pick with: outlined when chosen, plain otherwise. */
@Composable
fun Chip(text: String, selected: Boolean, onClick: () -> Unit) {
    Box(
        Modifier
            .height(32.dp)
            .clip(Shape.control)
            .background(if (selected) palette.surface else Color.Transparent)
            .border(BorderStroke(1.dp, if (selected) palette.outline else Color.Transparent), Shape.control)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(text, style = Type.caption, color = if (selected) palette.ink else palette.inkSoft, maxLines = 1)
    }
}

/** A text field like Geist's: the field colour with a hairline. */
@Composable
fun Field(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    singleLine: Boolean = true,
    textStyle: TextStyle = Type.body,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    minHeight: Dp = 44.dp,
) {
    BasicTextField(
        value = value,
        onValueChange = onValueChange,
        singleLine = singleLine,
        textStyle = textStyle.copy(color = palette.ink),
        cursorBrush = SolidColor(palette.accent),
        keyboardOptions = keyboardOptions,
        keyboardActions = keyboardActions,
        modifier = modifier,
        decorationBox = { inner ->
            Box(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = minHeight)
                    .clip(Shape.control)
                    .background(palette.field)
                    .border(BorderStroke(1.dp, palette.outline), Shape.control)
                    .padding(horizontal = 12.dp, vertical = 11.dp),
                contentAlignment = if (singleLine) Alignment.CenterStart else Alignment.TopStart,
            ) {
                if (value.isEmpty()) {
                    Text(placeholder, style = textStyle, color = palette.inkSoft)
                }
                inner()
            }
        },
    )
}

/** A field-shaped button showing a value, for the pickers. */
@Composable
fun PickerField(text: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Box(
        modifier
            .height(44.dp)
            .clip(Shape.control)
            .background(palette.field)
            .border(BorderStroke(1.dp, palette.outline), Shape.control)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        contentAlignment = Alignment.CenterStart,
    ) {
        Text(text, style = Type.body, color = palette.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

private val dayLabel = DateTimeFormatter.ofPattern("EEE d MMM yyyy")

/** A day, picked with Android's date picker. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DateField(date: LocalDate, onChange: (LocalDate) -> Unit, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    PickerField(date.format(dayLabel), { open = true }, modifier)
    if (open) {
        val state = rememberDatePickerState(
            initialSelectedDateMillis = date.atStartOfDay().toInstant(ZoneOffset.UTC).toEpochMilli(),
        )
        DatePickerDialog(
            onDismissRequest = { open = false },
            confirmButton = {
                PillButton("Done", {
                    state.selectedDateMillis?.let {
                        onChange(Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate())
                    }
                    open = false
                }, small = true, modifier = Modifier.padding(end = 12.dp))
            },
            dismissButton = { PillButton("Cancel", { open = false }, style = ButtonStyle.Ghost, small = true) },
        ) {
            DatePicker(state)
        }
    }
}

private val timeLabel = DateTimeFormatter.ofPattern("HH:mm")

/** A time of day, picked with Android's clock picker. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TimeField(time: LocalTime, onChange: (LocalTime) -> Unit, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    PickerField(time.format(timeLabel), { open = true }, modifier.width(84.dp))
    if (open) {
        val state = rememberTimePickerState(time.hour, time.minute, is24Hour = true)
        AlertDialog(
            onDismissRequest = { open = false },
            containerColor = palette.surface,
            confirmButton = {
                PillButton("Done", {
                    onChange(LocalTime.of(state.hour, state.minute))
                    open = false
                }, small = true)
            },
            dismissButton = { PillButton("Cancel", { open = false }, style = ButtonStyle.Ghost, small = true) },
            text = { TimePicker(state) },
        )
    }
}

/** Asks before something cannot be undone. */
@Composable
fun ConfirmDialog(title: String, body: String, action: String, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = palette.surface,
        shape = Shape.card,
        title = { Text(title, style = Type.title, color = palette.ink) },
        text = { Text(body, style = Type.body, color = palette.inkSoft) },
        confirmButton = { PillButton(action, onConfirm, style = ButtonStyle.Danger, small = true) },
        dismissButton = { PillButton("Cancel", onDismiss, style = ButtonStyle.Secondary, small = true) },
    )
}

/** A form that slides up from the bottom, with a title and a save button. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FormSheet(
    title: String,
    saveLabel: String,
    error: String?,
    onSave: () -> Unit,
    onDismiss: () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = palette.surface,
        shape = RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp),
    ) {
        Column(Modifier.padding(horizontal = 20.dp).padding(bottom = 28.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(title, style = Type.title, color = palette.ink)
            content()
            if (error != null) {
                Text(error, style = Type.caption, color = palette.danger)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PillButton(saveLabel, onSave)
                PillButton("Cancel", onDismiss, style = ButtonStyle.Secondary)
            }
        }
    }
}

/** A label on the left and a control on the right, as in a settings list. */
@Composable
fun SettingRow(label: String, detail: String = "", control: @Composable () -> Unit) {
    Row(Modifier.fillMaxWidth().heightIn(min = 52.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f).padding(end = 12.dp)) {
            Text(label, style = Type.body, color = palette.ink)
            if (detail.isNotEmpty()) {
                Text(detail, style = Type.caption, color = palette.inkSoft)
            }
        }
        control()
    }
}

/** A small coloured dot, for a class's colour. */
@Composable
fun Dot(colour: Color, size: Dp = 8.dp) {
    Box(Modifier.size(size).background(colour, CircleShape))
}
