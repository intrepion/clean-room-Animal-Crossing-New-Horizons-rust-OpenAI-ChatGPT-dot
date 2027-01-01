plugins { id("com.android.application") version "9.5.3" }
val projectVersion = Regex("(?m)^version = \"(0\\.[0-9]+\\.0)\"").find(file("../../Cargo.toml").readText())?.groupValues?.get(1)
    ?: error("Cannot determine workspace version")
android {
    namespace = "org.intrepion.driftwillow"
    val sdk = providers.gradleProperty("driftwillowCompileSdk").orElse("37").get().toInt()
    if (sdk == 37) {
        compileSdk { version = release(sdk) { minorApiLevel = 0 } }
    } else {
        compileSdk = sdk
    }
    buildToolsVersion = "36.0.0"
    ndkVersion = providers.gradleProperty("driftwillowNdk").orElse("30.0.16248370").get()
    defaultConfig {
        applicationId = "org.intrepion.driftwillow"
        minSdk = 26
        targetSdk = providers.gradleProperty("driftwillowCompileSdk").orElse("37").get().toInt()
        versionCode = 1_000_000 + projectVersion.split('.')[1].toInt()
        versionName = projectVersion
        ndk { abiFilters.addAll(listOf("arm64-v8a","x86_64")) }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures { buildConfig = false }
    packaging { jniLibs.useLegacyPackaging = false }
}
