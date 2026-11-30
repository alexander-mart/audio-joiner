import com.android.build.api.dsl.ApplicationExtension
import org.gradle.api.Plugin
import org.gradle.api.Project
import org.gradle.kotlin.dsl.configure
import org.gradle.kotlin.dsl.get

const val TASK_GROUP = "rust"

open class Config {
    lateinit var rootDirRel: String
}

/**
 * arm64-only Rust JNI integration (SPEC MVP). Universal / x86 flavors omitted.
 */
open class RustPlugin : Plugin<Project> {
    private lateinit var config: Config

    override fun apply(project: Project) = with(project) {
        config = extensions.create("rust", Config::class.java)

        val abiList = listOf("arm64-v8a")
        val archList = listOf("arm64")
        val targetsList = listOf("aarch64-linux-android")

        extensions.configure<ApplicationExtension> {
            flavorDimensions += "abi"
            productFlavors {
                create("arm64") {
                    dimension = "abi"
                    ndk {
                        abiFilters.add("arm64-v8a")
                    }
                }
            }
        }

        afterEvaluate {
            for (profile in listOf("debug", "release")) {
                val profileCapitalized = profile.replaceFirstChar { it.uppercaseChar() }
                val mergeTask = tasks.findByName("mergeArm64${profileCapitalized}JniLibFolders")
                val buildTask = tasks.register("rustBuildArm64$profileCapitalized") {
                    group = TASK_GROUP
                    description = "Build Rust cdylib for arm64 ($profile)"
                    doLast {
                        logger.lifecycle(
                            "Run `tauri android build` on a machine with the Android NDK; rustBuild is completed by the Tauri CLI.",
                        )
                    }
                }
                mergeTask?.dependsOn(buildTask)
                for (target in targetsList) {
                    tasks.register("rustBuildArm64${profileCapitalized}_$target") {
                        group = TASK_GROUP
                        dependsOn(buildTask)
                    }
                }
            }
        }
    }
}