package dev.studydesk.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.studydesk.app.focus.TimerSnapshot
import dev.studydesk.app.screens.FilePickers
import dev.studydesk.app.screens.FocusScreen
import dev.studydesk.app.screens.MoreScreen
import dev.studydesk.app.screens.NoteEditor
import dev.studydesk.app.screens.NotesScreen
import dev.studydesk.app.screens.ScheduleScreen
import dev.studydesk.app.screens.SettingsScreen
import dev.studydesk.app.screens.SpendingScreen
import dev.studydesk.app.screens.TasksScreen
import dev.studydesk.app.screens.TodayScreen
import dev.studydesk.app.ui.Hairline
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import dev.studydesk.core.NoteRecord

/** The tabs in the bottom bar. */
enum class Tab(val label: String, val icon: ImageVector) {
    Today("Today", Icons.Today),
    Schedule("Schedule", Icons.Calendar),
    Tasks("Tasks", Icons.Tasks),
    Focus("Focus", Icons.Timer),
    More("More", Icons.More),
}

/** The pages under More, opened on top of it. */
sealed interface Page {
    data object Spending : Page
    data object Notes : Page
    data class Note(val note: NoteRecord) : Page
    data object Settings : Page
}

/** The whole app: the open page above the bottom bar. */
@Composable
fun StudydeskApp(
    data: AppData,
    timer: TimerSnapshot,
    actions: Actions,
    files: FilePickers,
    exportCsv: () -> Unit,
    version: String,
    message: String?,
    messageShown: () -> Unit,
    startTab: Tab = Tab.Today,
    startPage: Page? = null,
) {
    var tab by rememberSaveable { mutableStateOf(startTab) }
    var page by remember { mutableStateOf(startPage) }
    val snackbar = remember { SnackbarHostState() }

    LaunchedEffect(message) {
        if (message != null) {
            snackbar.showSnackbar(message)
            messageShown()
        }
    }
    BackHandler(enabled = page != null) {
        page = if (page is Page.Note) Page.Notes else null
    }

    Box(Modifier.fillMaxSize().background(palette.background)) {
        Column(Modifier.fillMaxSize()) {
            // A new scroll position for each page.
            val key = page?.let { it::class.simpleName } ?: tab.name
            androidx.compose.runtime.key(key) {
                Column(
                    Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .statusBarsPadding()
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = 16.dp),
                ) {
                    when (val open = page) {
                        Page.Spending -> SpendingScreen(data, actions, exportCsv)
                        Page.Notes -> NotesScreen(data) { page = Page.Note(it) }
                        is Page.Note -> NoteEditor(open.note, actions) { page = Page.Notes }
                        Page.Settings -> SettingsScreen(data, actions, files, version)
                        null -> when (tab) {
                            Tab.Today -> TodayScreen(
                                data,
                                timer,
                                actions,
                                openFocus = { tab = Tab.Focus },
                                openTasks = { tab = Tab.Tasks },
                                openSpending = { tab = Tab.More; page = Page.Spending },
                            )
                            Tab.Schedule -> ScheduleScreen(data, actions)
                            Tab.Tasks -> TasksScreen(data, actions)
                            Tab.Focus -> FocusScreen(data, timer, actions)
                            Tab.More -> MoreScreen(
                                openSpending = { page = Page.Spending },
                                openNotes = { page = Page.Notes },
                                openSettings = { page = Page.Settings },
                            )
                        }
                    }
                }
            }
            BottomBar(tab, timer.running) { picked ->
                tab = picked
                page = null
            }
        }
        SnackbarHost(
            snackbar,
            Modifier.align(Alignment.BottomCenter).padding(bottom = 88.dp).navigationBarsPadding(),
        ) { shown ->
            Snackbar(
                containerColor = palette.ink,
                contentColor = palette.background,
                shape = dev.studydesk.app.ui.Shape.card,
            ) { Text(shown.visuals.message, style = Type.body) }
        }
    }
}

@Composable
private fun BottomBar(current: Tab, timerRunning: Boolean, pick: (Tab) -> Unit) {
    Column(Modifier.background(palette.surface).navigationBarsPadding()) {
        Hairline()
        Row(Modifier.fillMaxWidth().height(60.dp), horizontalArrangement = Arrangement.SpaceEvenly) {
            Tab.entries.forEach { tab ->
                val selected = tab == current
                val colour = if (selected) palette.ink else palette.inkSoft
                Column(
                    Modifier.weight(1f).clickable { pick(tab) }.padding(top = 8.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Box {
                        Icon(tab.icon, contentDescription = null, tint = colour, modifier = Modifier.size(24.dp))
                        // A dot on Focus while the timer runs.
                        if (tab == Tab.Focus && timerRunning) {
                            Box(
                                Modifier
                                    .align(Alignment.TopEnd)
                                    .size(8.dp)
                                    .background(palette.accent, CircleShape),
                            )
                        }
                    }
                    Spacer(Modifier.height(3.dp))
                    Text(tab.label, style = Type.caption.copy(fontSize = 11.sp), color = colour)
                }
            }
        }
    }
}
