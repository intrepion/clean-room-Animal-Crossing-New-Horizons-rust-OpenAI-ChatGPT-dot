fn main() {
    #[cfg(feature = "rpc")]
    {
        println!("cargo:rerun-if-changed=proto/island.proto");
        println!("cargo:rerun-if-changed=proto/island.pb");
        connectrpc_build::Config::new()
            .files(&["island.proto"])
            .descriptor_set("proto/island.pb")
            .include_file("_connectrpc.rs")
            .compile()
            .expect("generate official ConnectRPC message and service types");
    }
}
