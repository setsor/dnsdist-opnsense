--- quiche/src/build.rs.orig
+++ quiche/src/build.rs
@@ -232,14 +232,13 @@
             cfg.build_target("crypto").build().display().to_string()
         });
 
-        println!("cargo:rustc-link-arg=-Wl,-rpath,{bssl_dir}");
 
         let build_path = get_boringssl_platform_output_path();
         let mut build_dir = format!("{bssl_dir}/build/{build_path}");
 
         // If build directory doesn't exist, use the specified path as is.
         if !std::path::Path::new(&build_dir).is_dir() {
-            build_dir = bssl_dir;
+            build_dir = bssl_dir.clone();
         }
 
         println!("cargo:rustc-link-search=native={build_dir}");
@@ -247,7 +246,19 @@
         let bssl_link_kind = std::env::var("QUICHE_BSSL_LINK_KIND")
             .unwrap_or("static".to_string());
         println!("cargo:rustc-link-lib={bssl_link_kind}=ssl");
+
+        if bssl_link_kind != "static" {
+            println!("cargo:rustc-link-arg=-Wl,-rpath,{bssl_dir}");
+        }
         println!("cargo:rustc-link-lib={bssl_link_kind}=crypto");
+
+        if matches!(
+            std::env::var("CARGO_CFG_TARGET_OS").as_deref(),
+            Ok("freebsd")
+        ) {
+            println!("cargo:rustc-link-lib=dylib=c++");
+            println!("cargo:rustc-link-lib=dylib=cxxrt");
+        }
     }
 
     if cfg!(feature = "boringssl-boring-crate") {
