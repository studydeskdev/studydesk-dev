package dev.studydesk.app.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.PathBuilder
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

/**
 * Line icons on a 24-unit grid, drawn with round 1.75 strokes in the manner
 * of Geist's and Lucide's icons. Tinted wherever they are shown.
 */
object Icons {
    private fun icon(name: String, draw: PathBuilder.() -> Unit): ImageVector =
        ImageVector.Builder(name, 24.dp, 24.dp, 24f, 24f).apply {
            path(
                stroke = SolidColor(Color.Black),
                strokeLineWidth = 1.75f,
                strokeLineCap = StrokeCap.Round,
                strokeLineJoin = StrokeJoin.Round,
                pathBuilder = draw,
            )
        }.build()

    private fun PathBuilder.circle(cx: Float, cy: Float, r: Float) {
        moveTo(cx - r, cy)
        arcTo(r, r, 0f, isMoreThanHalf = true, isPositiveArc = true, x1 = cx + r, y1 = cy)
        arcTo(r, r, 0f, isMoreThanHalf = true, isPositiveArc = true, x1 = cx - r, y1 = cy)
        close()
    }

    private fun PathBuilder.roundRect(x: Float, y: Float, w: Float, h: Float, r: Float) {
        moveTo(x + r, y)
        lineTo(x + w - r, y)
        arcTo(r, r, 0f, false, true, x + w, y + r)
        lineTo(x + w, y + h - r)
        arcTo(r, r, 0f, false, true, x + w - r, y + h)
        lineTo(x + r, y + h)
        arcTo(r, r, 0f, false, true, x, y + h - r)
        lineTo(x, y + r)
        arcTo(r, r, 0f, false, true, x + r, y)
        close()
    }

    /** A sun: the day at a glance. */
    val Today = icon("today") {
        circle(12f, 12f, 4f)
        for ((x1, y1, x2, y2) in listOf(
            listOf(12f, 2f, 12f, 4f), listOf(12f, 20f, 12f, 22f),
            listOf(2f, 12f, 4f, 12f), listOf(20f, 12f, 22f, 12f),
            listOf(4.9f, 4.9f, 6.3f, 6.3f), listOf(17.7f, 17.7f, 19.1f, 19.1f),
            listOf(4.9f, 19.1f, 6.3f, 17.7f), listOf(17.7f, 6.3f, 19.1f, 4.9f),
        )) {
            moveTo(x1, y1)
            lineTo(x2, y2)
        }
    }

    val Calendar = icon("calendar") {
        roundRect(3f, 4.5f, 18f, 16.5f, 2.5f)
        moveTo(3f, 9.5f); lineTo(21f, 9.5f)
        moveTo(8f, 2.5f); lineTo(8f, 6.5f)
        moveTo(16f, 2.5f); lineTo(16f, 6.5f)
    }

    val Tasks = icon("tasks") {
        circle(12f, 12f, 9f)
        moveTo(8.5f, 12.2f); lineTo(11f, 14.6f); lineTo(15.8f, 9.6f)
    }

    val Timer = icon("timer") {
        circle(12f, 13.5f, 7.5f)
        moveTo(12f, 13.5f); lineTo(12f, 9.5f)
        moveTo(10f, 2.5f); lineTo(14f, 2.5f)
        moveTo(18.5f, 6.5f); lineTo(19.8f, 5.2f)
    }

    val More = icon("more") {
        circle(5f, 12f, 1f)
        circle(12f, 12f, 1f)
        circle(19f, 12f, 1f)
    }

    val Wallet = icon("wallet") {
        roundRect(3f, 6f, 18f, 13f, 2.5f)
        moveTo(3f, 10f); lineTo(21f, 10f)
        moveTo(16f, 14.5f); lineTo(17.5f, 14.5f)
    }

    val Note = icon("note") {
        moveTo(14f, 3f); lineTo(6.5f, 3f)
        arcTo(1.5f, 1.5f, 0f, false, false, 5f, 4.5f)
        lineTo(5f, 19.5f)
        arcTo(1.5f, 1.5f, 0f, false, false, 6.5f, 21f)
        lineTo(17.5f, 21f)
        arcTo(1.5f, 1.5f, 0f, false, false, 19f, 19.5f)
        lineTo(19f, 8f)
        close()
        moveTo(14f, 3f); lineTo(14f, 8f); lineTo(19f, 8f)
        moveTo(8.5f, 13f); lineTo(15.5f, 13f)
        moveTo(8.5f, 16.5f); lineTo(13f, 16.5f)
    }

    /** Three sliders, as on the desktop. */
    val Settings = icon("settings") {
        moveTo(4f, 6.5f); lineTo(20f, 6.5f)
        moveTo(4f, 12f); lineTo(20f, 12f)
        moveTo(4f, 17.5f); lineTo(20f, 17.5f)
        circle(15f, 6.5f, 2f)
        circle(8.5f, 12f, 2f)
        circle(13f, 17.5f, 2f)
    }

    val Plus = icon("plus") {
        moveTo(12f, 5f); lineTo(12f, 19f)
        moveTo(5f, 12f); lineTo(19f, 12f)
    }

    val Close = icon("close") {
        moveTo(6f, 6f); lineTo(18f, 18f)
        moveTo(18f, 6f); lineTo(6f, 18f)
    }

    val Pencil = icon("pencil") {
        moveTo(16.5f, 3.5f); lineTo(20.5f, 7.5f); lineTo(8f, 20f); lineTo(4f, 20f); lineTo(4f, 16f); close()
        moveTo(14f, 6f); lineTo(18f, 10f)
    }

    val Trash = icon("trash") {
        moveTo(4f, 7f); lineTo(20f, 7f)
        moveTo(9f, 7f); lineTo(9f, 4.5f); lineTo(15f, 4.5f); lineTo(15f, 7f)
        moveTo(6.5f, 7f); lineTo(7.5f, 20f); lineTo(16.5f, 20f); lineTo(17.5f, 7f)
    }

    val Left = icon("left") {
        moveTo(14.5f, 6f); lineTo(8.5f, 12f); lineTo(14.5f, 18f)
    }

    val Right = icon("right") {
        moveTo(9.5f, 6f); lineTo(15.5f, 12f); lineTo(9.5f, 18f)
    }

    val Back = icon("back") {
        moveTo(19f, 12f); lineTo(5f, 12f)
        moveTo(11f, 6f); lineTo(5f, 12f); lineTo(11f, 18f)
    }

    val Search = icon("search") {
        circle(11f, 11f, 6.5f)
        moveTo(16f, 16f); lineTo(20.5f, 20.5f)
    }

    val Check = icon("check") {
        moveTo(5f, 12.5f); lineTo(10f, 17.5f); lineTo(19f, 7f)
    }
}
