import javax.inject.Inject

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.roborazzi)
}

/** The Cargo workspace the shared core lives in. */
val workspace: File = rootProject.projectDir.resolve("../..").canonicalFile
val androidNdkVersion = "29.0.14206865"

/** `cargo` from rustup, which Gradle's daemon may not find on its PATH. */
val cargoPath: String = File(System.getProperty("user.home"), ".cargo/bin/cargo")
    .takeIf { it.exists() }?.path ?: "cargo"

android {
    namespace = "dev.studydesk.app"
    compileSdk = 37
    ndkVersion = androidNdkVersion

    defaultConfig {
        applicationId = "dev.studydesk.app"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.3.0"
        ndk { abiFilters += listOf("arm64-v8a", "x86_64") }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    // Screenshots of the screens, drawn on the computer by Robolectric.
    testOptions {
        unitTests {
            isIncludeAndroidResources = true
        }
    }
}

/** Builds the shared Rust core for the phone's processors. */
abstract class CargoNdkTask : DefaultTask() {
    @get:Inject abstract val exec: ExecOperations

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val crates: DirectoryProperty

    @get:Input abstract val cargo: Property<String>
    @get:Input abstract val ndkDir: Property<String>
    @get:OutputDirectory abstract val outDir: DirectoryProperty

    @TaskAction
    fun build() {
        exec.exec {
            workingDir(crates.get().asFile.parentFile)
            environment("ANDROID_NDK_HOME", ndkDir.get())
            commandLine(
                cargo.get(), "ndk",
                "-t", "arm64-v8a", "-t", "x86_64", "-P", "26",
                "-o", outDir.get().asFile.path,
                "build", "--profile", "mobile", "-p", "studydesk-mobile", "--lib",
            )
        }
    }
}

/** Writes the Kotlin side of the core's interface with UniFFI. */
abstract class UniffiKotlinTask : DefaultTask() {
    @get:Inject abstract val exec: ExecOperations

    @get:InputDirectory
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val crates: DirectoryProperty

    @get:Input abstract val cargo: Property<String>
    @get:OutputDirectory abstract val outDir: DirectoryProperty

    @TaskAction
    fun generate() {
        val workspace = crates.get().asFile.parentFile
        // The bindings are read from a library built for this computer.
        exec.exec {
            workingDir(workspace)
            commandLine(cargo.get(), "build", "-p", "studydesk-mobile", "--lib")
        }
        val library = listOf("so", "dylib", "dll")
            .map { workspace.resolve("target/debug/libstudydesk_mobile.$it") }
            .first { it.exists() }
        outDir.get().asFile.deleteRecursively()
        exec.exec {
            workingDir(workspace)
            commandLine(
                cargo.get(), "run", "-q", "-p", "studydesk-mobile", "--bin", "uniffi-bindgen", "--",
                "generate", "--library", library.path, "--language", "kotlin", "--no-format",
                "--out-dir", outDir.get().asFile.path,
            )
        }
    }
}

val cargoNdk = tasks.register<CargoNdkTask>("cargoNdk") {
    crates.set(workspace.resolve("crates"))
    cargo.set(cargoPath)
    ndkDir.set(
        androidComponents.sdkComponents.sdkDirectory.map {
            it.dir("ndk/$androidNdkVersion").asFile.path
        },
    )
    outDir.set(layout.buildDirectory.dir("rust/jniLibs"))
}

val uniffiKotlin = tasks.register<UniffiKotlinTask>("uniffiKotlin") {
    crates.set(workspace.resolve("crates"))
    cargo.set(cargoPath)
    outDir.set(layout.buildDirectory.dir("generated/uniffi/kotlin"))
}

androidComponents {
    onVariants { variant ->
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, CargoNdkTask::outDir)
        variant.sources.kotlin?.addGeneratedSourceDirectory(uniffiKotlin, UniffiKotlinTask::outDir)
    }
}

dependencies {
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.foundation)
    implementation(libs.compose.material3)
    implementation(libs.compose.ui.tooling.preview)
    implementation(libs.activity.compose)
    implementation(libs.lifecycle.runtime.compose)
    implementation(libs.lifecycle.viewmodel.compose)
    implementation(libs.core.ktx)
    implementation(libs.coroutines.android)
    implementation("${libs.jna.get()}@aar")
    debugImplementation(libs.compose.ui.tooling)
    debugImplementation(libs.compose.ui.test.manifest)

    testImplementation(platform(libs.compose.bom))
    testImplementation(libs.compose.ui.test.junit4)
    testImplementation(libs.roborazzi)
    testImplementation(libs.roborazzi.compose)
    testImplementation(libs.robolectric)
    testImplementation(libs.junit)
}
