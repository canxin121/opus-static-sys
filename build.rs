use std::process::Command;

fn main() {
  if cfg!(target_os = "macos") {
    if let Ok(output) = Command::new("rustc").args(&["--print", "deployment-target"]).output() {
      if output.status.success() {
        if let Some(target) = std::str::from_utf8(&output.stdout)
          .unwrap()
          .strip_prefix("deployment_target=")
          .map(|v| v.trim())
          .map(ToString::to_string)
        {
          unsafe {
            std::env::set_var("MACOSX_DEPLOYMENT_TARGET", target);
          }
        }
      }
    }
  }

  let dest = cmake::Config::new("opus")
    .profile("Release")
    .define("OPUS_BUILD_TESTING", "OFF")
    .define("OPUS_BUILD_SHARED_LIBRARY", "OFF")
    .define("OPUS_BUILD_PROGRAMS", "OFF")
    .define("OPUS_ENABLE_FLOAT_API", "ON")
    .define("OPUS_INSTALL_PKG_CONFIG_MODULE", "ON")
    .define("OPUS_INSTALL_CMAKE_CONFIG_MODULE", "ON")
    // Disable IPO/LTO to avoid GCC LTO objects that rust-lld cannot consume.
    .define("CMAKE_INTERPROCEDURAL_OPTIMIZATION", "FALSE")
    // Ensure we always emit PIC objects so linking into a PIE works reliably.
    .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
    .build();
  println!("cargo:root={}", dest.display());
#[cfg(target_os = "windows")]
{
  println!("cargo:include={}\\include", dest.display());
  println!("cargo:lib_path={}\\lib", dest.display());
  println!("cargo:lib={}\\lib\\opus.lib", dest.display());
  println!("cargo:rustc-link-search=native={}\\lib", dest.display());
}
#[cfg(not(target_os = "windows"))]
{
  let include_dir = dest.join("include");
  let mut lib_dir = dest.join("lib");
  let mut lib_path = lib_dir.join("libopus.a");
  if !lib_path.exists() {
    let lib64_dir = dest.join("lib64");
    let lib64_path = lib64_dir.join("libopus.a");
    if lib64_path.exists() {
      lib_dir = lib64_dir;
      lib_path = lib64_path;
    } else {
      let build_dir = dest.join("build");
      let build_path = build_dir.join("libopus.a");
      if build_path.exists() {
        lib_dir = build_dir;
        lib_path = build_path;
      }
    }
  }
  println!("cargo:include={}", include_dir.display());
  println!("cargo:lib_path={}", lib_dir.display());
  println!("cargo:lib={}", lib_path.display());
  println!("cargo:rustc-link-search=native={}", lib_dir.display());
}
  println!("cargo:rustc-link-lib=static=opus");
}
