plugins {
    // Held at 2.4.21: CodeQL 2.27.7 requires Kotlin < 2.4.30 (2.5.0 fails :compileKotlin).
    kotlin("jvm") version "2.4.21"
    kotlin("plugin.serialization") version "2.4.21"
    `maven-publish`
    signing
    id("io.github.gradle-nexus.publish-plugin") version "2.0.0"
    id("io.github.ben-manes.versions") version "0.67.0"
    id("org.jlleitschuh.gradle.ktlint") version "15.0.1"
}

group = "io.ekodb"
version = "0.42.0"

// ktlint lint gate. The enabled rule subset is configured in .editorconfig
// (aggressive reflow/wrapping opinions are disabled — see that file). The
// engine version is pinned so local `make lint-kotlin`, CI, and the ktlint CLI
// used to develop the config all evaluate the identical ruleset.
ktlint {
    version.set("1.5.0")
}

repositories {
    mavenCentral()
}

dependencies {
    // Kotlin
    implementation(kotlin("stdlib"))

    // Coroutines for async operations
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0")

    // Serialization
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
    // MessagePack core: the REST MessagePack format and the WebSocket binary
    // transport, both of which the server speaks as msgpack.
    implementation("org.msgpack:msgpack-core:0.9.12")

    // HTTP client
    implementation("io.ktor:ktor-client-core:3.6.2")
    // The default engine: the JDK's HttpClient, so TLS is the running JDK's (JSSE).
    implementation("io.ktor:ktor-client-java:3.6.2")
    implementation("io.ktor:ktor-client-content-negotiation:3.6.2")
    implementation("io.ktor:ktor-serialization-kotlinx-json:3.6.2")
    implementation("io.ktor:ktor-client-websockets:3.6.2")
    implementation("io.ktor:ktor-client-logging:3.6.2")
    implementation("io.ktor:ktor-client-encoding:3.6.2")

    // Testing
    testImplementation(kotlin("test"))
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.11.0")
    testImplementation("io.ktor:ktor-client-mock:3.6.2")
    // A second real engine, for the tests that supply their own client.
    testImplementation("io.ktor:ktor-client-cio:3.6.2")
}

tasks.test {
    useJUnitPlatform()
}

kotlin {
    jvmToolchain(17)
}

// Generate sources JAR
val sourcesJar = tasks.register<Jar>("sourcesJar") {
    archiveClassifier.set("sources")
    from(sourceSets.main.get().allSource)
}

// Generate javadoc JAR (empty for Kotlin, but required by Maven Central)
val javadocJar = tasks.register<Jar>("javadocJar") {
    archiveClassifier.set("javadoc")
}

publishing {
    publications {
        create<MavenPublication>("maven") {
            from(components["java"])
            artifact(sourcesJar)
            artifact(javadocJar)

            pom {
                name.set("ekoDB Kotlin Client")
                description.set("Official Kotlin client library for ekoDB")
                url.set("https://github.com/ekoDB/ekodb-client")

                licenses {
                    license {
                        name.set("MIT License")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }

                developers {
                    developer {
                        id.set("ekodb")
                        name.set("ekoDB Team")
                        email.set("support@ekodb.io")
                    }
                }

                scm {
                    connection.set("scm:git:git://github.com/ekoDB/ekodb-client.git")
                    developerConnection.set("scm:git:ssh://github.com/ekoDB/ekodb-client.git")
                    url.set("https://github.com/ekoDB/ekodb-client")
                }
            }
        }
    }

    // No custom repositories needed - nexusPublishing handles it
}

signing {
    val signingKey = project.findProperty("signingInMemoryKey") as String? ?: System.getenv("SIGNING_KEY")
    val signingPassword = project.findProperty("signingInMemoryKeyPassword") as String? ?: System.getenv("SIGNING_PASSWORD")

    if (signingKey != null && signingPassword != null) {
        useInMemoryPgpKeys(signingKey, signingPassword)
    }

    sign(publishing.publications["maven"])
}

nexusPublishing {
    repositories {
        sonatype {
            nexusUrl.set(uri("https://central.sonatype.com/api/v1/publisher/"))
            snapshotRepositoryUrl.set(uri("https://central.sonatype.com/api/v1/publisher/"))

            username.set(project.findProperty("ossrhUsername") as String? ?: System.getenv("OSSRH_USERNAME"))
            password.set(project.findProperty("ossrhPassword") as String? ?: System.getenv("OSSRH_PASSWORD"))
        }
    }

    // Use new publishing API
    useStaging.set(false)
}

// Explicit opt-in: this contract creates and deletes one disposable collection.
// Missing credentials fail this task; normal unit tests never contact a server.
tasks.test {
    exclude("**/VectorLiveContractTest.class")
}

tasks.register<Test>("vectorLiveTest") {
    description = "Run the bounded Vector insert/search contract using EKODB_BASE_URL and EKODB_API_KEY"
    group = "verification"
    testClassesDirs = sourceSets.test.get().output.classesDirs
    classpath = sourceSets.test.get().runtimeClasspath
    include("**/VectorLiveContractTest.class")
    useJUnitPlatform()
    outputs.upToDateWhen { false }
}

// Every resolved configuration is locked (gradle.lockfile) and every downloaded artifact is checked
// against gradle/verification-metadata.xml (#386), so a build can be reproduced offline from a
// verified set and a substituted artifact fails the build. After changing a dependency, refresh
// both with `make lock-kotlin`.
dependencyLocking {
    lockAllConfigurations()
}

tasks.register("resolveAndLockAll") {
    description = "Resolves every configuration, so --write-locks records them all (#386)."
    notCompatibleWithConfigurationCache("Resolves configurations at execution time")
    doFirst {
        require(gradle.startParameter.isWriteDependencyLocks) { "run with --write-locks" }
    }
    doLast {
        configurations.filter { it.isCanBeResolved }.forEach { it.resolve() }
    }
}
