import org.gradle.api.Plugin
import org.gradle.api.Project

class RegisterRustPlugin : Plugin<Project> {
    override fun apply(project: Project) {
        project.plugins.apply(RustPlugin::class.java)
    }
}