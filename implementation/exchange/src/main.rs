fn main() {
    let outcome = (|| {
        let args = std::env::args_os().skip(1).collect::<Vec<_>>();
        let checker = if args.is_empty() {
            trame_exchange::build_checker()?
        } else if args.len() == 2 && args[0] == "--checker" {
            std::path::PathBuf::from(&args[1]).canonicalize()?
        } else {
            return Err("usage: trame-exchange [--checker TRUSTED_DEVELOPMENT_BINARY]".into());
        };
        trame_exchange::run_public(&checker)
    })();
    match outcome {
        Ok(report) => println!(
            "{}",
            trame_wire::compact::to_string(&report).expect("report encoding")
        ),
        Err(error) => {
            println!(
                "{}",
                trame_wire::compact::to_string(&trame_wire::compact::value!({"format":"trame.exchange-regression/1","verification":"failed","released":null,"diagnostics":[error.to_string()]})).expect("error report encoding")
            );
            std::process::exit(4);
        }
    }
}
