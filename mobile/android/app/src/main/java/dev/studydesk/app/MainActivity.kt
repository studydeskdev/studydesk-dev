package dev.studydesk.app

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.studydesk.app.focus.FocusTimer
import dev.studydesk.app.reminders.Reminders
import dev.studydesk.app.screens.FilePickers
import dev.studydesk.app.ui.StudydeskTheme
import java.time.LocalDate
import java.time.YearMonth

class MainActivity : ComponentActivity() {
    private val model: AppViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        Notifications.createChannels(this)

        setContent {
            val data by model.data.collectAsStateWithLifecycle()
            val timer by FocusTimer.snapshot.collectAsStateWithLifecycle()
            val message by model.message.collectAsStateWithLifecycle()

            val askNotifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
            LaunchedEffect(Unit) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && !Notifications.allowed(this@MainActivity)) {
                    askNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
                }
            }

            val exportData = rememberLauncherForActivityResult(
                ActivityResultContracts.CreateDocument("application/vnd.sqlite3"),
            ) { uri -> uri?.let(model::exportData) }
            val importData = rememberLauncherForActivityResult(
                ActivityResultContracts.OpenDocument(),
            ) { uri -> uri?.let(model::importData) }
            val exportCalendar = rememberLauncherForActivityResult(
                ActivityResultContracts.CreateDocument("text/calendar"),
            ) { uri -> uri?.let(model::exportCalendar) }
            val exportCsv = rememberLauncherForActivityResult(
                ActivityResultContracts.CreateDocument("text/csv"),
            ) { uri -> uri?.let(model::exportCsv) }

            StudydeskTheme(data.theme) {
                StudydeskApp(
                    data = data,
                    timer = timer,
                    actions = model,
                    files = FilePickers(
                        exportData = { exportData.launch("studydesk-${LocalDate.now()}.sqlite") },
                        importData = { importData.launch(arrayOf("*/*")) },
                        exportCalendar = { exportCalendar.launch("studydesk.ics") },
                    ),
                    exportCsv = {
                        val month: YearMonth = data.month
                        exportCsv.launch("spending-$month.csv")
                    },
                    version = packageManager.getPackageInfo(packageName, 0).versionName.orEmpty(),
                    message = message,
                    messageShown = model::messageShown,
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        // The day may have changed, a phase may have ended, a reminder may be due.
        Thread {
            FocusTimer.load(this)
            FocusTimer.finishIfDue(this)
            Reminders.refresh(this)
        }.start()
        model.reload()
    }
}
