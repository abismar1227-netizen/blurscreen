// Windows용 빌드일 때만 실행 파일에 앱 아이콘과 버전 정보를 넣는다
// (다른 OS에서는 embed-resource가 아무 일도 하지 않음).
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/blurscreen.rc");
    println!("cargo:rerun-if-changed=packaging/windows/app.ico");

    // Cargo.toml의 version → 리소스 파일이 읽을 헤더
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let header = format!(
        "#define BS_VER_MAJOR {}\n#define BS_VER_MINOR {}\n#define BS_VER_PATCH {}\n#define BS_VER_STR \"{}\"\n",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
        env!("CARGO_PKG_VERSION"),
    );
    std::fs::write(out_dir.join("blurscreen_version.h"), header).unwrap();

    embed_resource::compile(
        "packaging/windows/blurscreen.rc",
        embed_resource::ParamsIncludeDirs([out_dir]),
    )
    .manifest_optional()
    .unwrap();
}
