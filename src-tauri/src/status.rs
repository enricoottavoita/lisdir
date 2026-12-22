//! The status report of the tray menu: is the helper up, how much is indexed, and how each network folder fared, read
//! back from walk.log. Plain text, opened in Notepad, so a share that stopped updating shows without reading logs.
use crate::{fmt, query::Clock, t};
use std::collections::HashMap;

/// What walk.log says about one network folder, as of its last line.
#[derive(Default, Debug, PartialEq, Clone, Copy)]
struct Share {
    /// the last walk that was kept: when it ended, and how long it took (seconds)
    ok: Option<(i64, u64)>,
    /// walks rejected or abandoned since then, and when the first of them ended
    fails: usize,
    failing_since: Option<i64>,
    /// a walk that started and has not ended yet
    running_since: Option<i64>,
}

/// Lines are `<unix secs> <root> start`, `<secs> <root> dirs=.. failed=.. took=..s ok|rejected` and
/// `<secs> <root> abandoned after ..s`. A root may hold spaces (`\\nas\my share`), so it ends where a known tail begins.
fn shares(log: &str) -> HashMap<String, Share> {
    let mut out: HashMap<String, Share> = HashMap::new();
    for line in log.lines() {
        let Some((at, rest)) = line.split_once(' ') else { continue };
        let Ok(at) = at.parse::<i64>() else { continue };
        let Some(cut) = [" start", " dirs=", " abandoned after "].iter().filter_map(|m| rest.rfind(m)).max() else { continue };
        let (root, tail) = rest.split_at(cut);
        let s = out.entry(root.to_string()).or_default();
        if tail == " start" {
            s.running_since = Some(at);
            continue;
        }
        s.running_since = None;
        if tail.ends_with(" ok") {
            let took = tail.split(' ').find_map(|w| w.strip_prefix("took=")?.strip_suffix('s')?.parse().ok()).unwrap_or(0);
            *s = Share { ok: Some((at, took)), ..Default::default() };
        } else {
            s.failing_since.get_or_insert(at);
            s.fails += 1;
        }
    }
    out
}

/// The report. `helper`: its item count and whether it is still indexing, None when it is not running. `network`: each
/// network folder this process indexes, with its item count.
pub fn report(clock: &Clock, helper: Option<(usize, bool)>, network: &[(String, usize)], walk_log: &str) -> String {
    let n = |c: usize| fmt::grouped(c);
    let mut out = format!("lisdir {} – {} {}\n\n", env!("CARGO_PKG_VERSION"), t("status at", "stato al"), clock.stamp(clock.now()));
    out += t("Local disks (searched by the elevated helper)\n", "Dischi locali (cercati dal servizio elevato)\n");
    out += &match helper {
        Some((c, busy)) => format!(
            "  {} – {} {}{}\n",
            t("running", "attivo"),
            n(c),
            t("items", "elementi"),
            if busy { t(", still indexing", ", indicizzazione in corso") } else { "" }
        ),
        None => t(
            "  NOT RUNNING: local disks cannot be searched. lisdir starts it again within 10 seconds; if this stays, see helper.log\n",
            "  NON ATTIVO: i dischi locali non si possono cercare. lisdir lo riavvia entro 10 secondi; se resta così, vedi helper.log\n",
        )
        .to_string(),
    };
    out += t("\nNetwork folders\n", "\nCartelle di rete\n");
    if network.is_empty() {
        out += t("  none\n", "  nessuna\n");
    }
    let log = shares(walk_log);
    for (root, items) in network {
        out += &format!("  {root}  {} {}", n(*items), t("items", "elementi"));
        let s = log.get(root).copied().unwrap_or_default();
        if let Some(since) = s.running_since {
            out += &format!(" – {} {}", t("walk running since", "percorso in corso dal"), clock.stamp(since));
        }
        if s.fails > 0 {
            out += &format!(
                " – {} {} {} {}",
                t("CANNOT BE REACHED:", "NON RAGGIUNGIBILE:"),
                n(s.fails),
                t("failed walks since", "percorsi falliti dal"),
                clock.stamp(s.failing_since.unwrap_or(0))
            );
        }
        match s.ok {
            Some((at, took)) => {
                out += &format!(" – {} {} ({took} s)", t("last full walk", "ultimo percorso completo"), clock.stamp(at));
                if clock.now() - at > 86_400 {
                    out += t(", MORE THAN A DAY AGO", ", PIÙ DI UN GIORNO FA");
                }
            }
            None => out += &format!(" – {}", t("no full walk logged yet", "nessun percorso completo registrato")),
        }
        out += "\n";
    }
    out += &format!(
        "\n{}\n  {}\n",
        t("Logs, in the same folder as this file:", "Registri, nella stessa cartella di questo file:"),
        "walk.log, helper.log"
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "100 X: start\n200 X: dirs=5 failed=0 took=100s ok\n300 G: start\n301 G: dirs=1 failed=1 took=0s rejected\n\
        400 G: start\n401 G: dirs=1 failed=1 took=0s rejected\n500 \\\\nas\\my share start\n900 X: start\n\
        950 X: abandoned after 50s\nnot a line\n";

    #[test]
    fn reads_each_folder_from_the_walk_log() {
        let s = shares(LOG);
        assert_eq!(s["X:"], Share { ok: Some((200, 100)), fails: 1, failing_since: Some(950), running_since: None });
        assert_eq!(s["G:"], Share { ok: None, fails: 2, failing_since: Some(301), running_since: None });
        assert_eq!(s["\\\\nas\\my share"].running_since, Some(500));
        let again = format!("{LOG}1000 G: dirs=9 failed=0 took=3s ok\n");
        assert_eq!(shares(&again)["G:"], Share { ok: Some((1000, 3)), ..Default::default() }, "a kept walk clears the failures");
    }

    #[test]
    fn the_report_flags_what_is_wrong() {
        let clock = Clock::new(200 + 2 * 86_400, 0);
        let r = report(&clock, None, &[("X:".into(), 53_627), ("G:".into(), 0), ("U:".into(), 7)], LOG);
        let (down, unreachable, old, none) = (
            t("NOT RUNNING", "NON ATTIVO"),
            t("CANNOT BE REACHED", "NON RAGGIUNGIBILE"),
            t("MORE THAN A DAY AGO", "PIÙ DI UN GIORNO FA"),
            t("no full walk", "nessun percorso completo"),
        );
        assert!(r.contains(down), "{r}");
        let line = |root: &str| r.lines().find(|l| l.trim_start().starts_with(root)).unwrap().to_string();
        assert!(line("X:").contains(old) && line("X:").contains(unreachable), "{r}");
        assert!(line("G:").contains(&format!("{unreachable}: 2")) && line("G:").contains(none), "{r}");
        assert!(line("U:").contains(none), "{r}");
    }
}
