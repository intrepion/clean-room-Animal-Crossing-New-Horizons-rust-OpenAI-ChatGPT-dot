plugins { id("com.android.application") version "9.5.3" }
val projectVersion = Regex("(?m)^version = \"(0\\.[0-9]+\\.0)\"").find(file("../../Cargo.toml").readText())?.groupValues?.get(1)
    ?: error("Cannot determine workspace version")
android {
    namespace = "org.intrepion.driftwillow"
    compileSdk = 37
    buildToolsVersion = "36.0.0"
    ndkVersion = "30.0.16248370"
    defaultConfig {
        applicationId = "org.intrepion.driftwillow"
        minSdk = 26
        targetSdk = 37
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
