plugins {
    id("kotlin")
}

kotlin {
    jvmToolchain(21)
}

repositories {
    mavenCentral()
}

dependencies {
    implementation(project(":monfluo-oxide-kotlin"))
}
