package dev.studydesk.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.Text
import dev.studydesk.core.Studydesk

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val studydesk = Studydesk.open(filesDir.resolve("studydesk").path)
        setContent { Text("Classes: ${studydesk.classes().size}") }
    }
}
