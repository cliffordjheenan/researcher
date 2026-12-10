fn main() {
  // The researcher plugin is bundled as a resource (tauri.conf.json, bundle.resources) and copied into the build when
  // this script runs. Cargo reruns it for a directory when any file under it changes, so a new study always gets the
  // plugin's current template.
  println!("cargo:rerun-if-changed=../../plugins/researcher");
  tauri_build::build()
}
