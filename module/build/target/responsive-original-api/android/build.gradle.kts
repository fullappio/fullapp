allprojects {
    repositories {
        google()
        mavenCentral()
    }
}

val newBuildDir: Directory =
    rootProject.layout.buildDirectory
        .dir("../../build")
        .get()
rootProject.layout.buildDirectory.value(newBuildDir)

subprojects {
    val newSubprojectBuildDir: Directory = newBuildDir.dir(project.name)
    project.layout.buildDirectory.value(newSubprojectBuildDir)
}
// FullApp: plugins made for an older Android Gradle Plugin, as FlutterFlow's android/build.gradle handles them:
// a namespace when theirs has none (record 4.4.4: "Namespace not specified"), compileSdk 36, and Kotlin's JVM target
// matched to their Java one.
subprojects {
    afterEvaluate {
        val android = extensions.findByName("android") as? com.android.build.gradle.BaseExtension ?: return@afterEvaluate
        if (android.namespace == null) android.namespace = group.toString()
        if (!plugins.hasPlugin("com.android.library")) return@afterEvaluate
        android.compileSdkVersion(36)
        // Java's target is final only once the tasks are configured.
        tasks.withType(org.jetbrains.kotlin.gradle.tasks.KotlinJvmCompile::class.java).configureEach {
            val java = android.compileOptions.targetCompatibility
            val target = if (java.isCompatibleWith(JavaVersion.VERSION_1_8)) java.toString() else "1.8"
            compilerOptions.jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.fromTarget(target))
        }
    }
}
// FullApp: end of the plugin fixes
subprojects {
    project.evaluationDependsOn(":app")
}

tasks.register<Delete>("clean") {
    delete(rootProject.layout.buildDirectory)
}
