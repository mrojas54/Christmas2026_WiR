//! Read exercise pull requests from the checkout's GitHub fork.

use std::{
    env,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

use serde::Deserialize;

use crate::progress::{DAY_COUNT, Progress, Status};

const PER_PAGE: usize = 100;
const ORIGINAL_WORKSHOP: &str = "CarolineMorton/Christmas2026_WiR";

#[derive(Deserialize)]
struct PullRequest {
    head: Head,
    state: String,
    merged_at: Option<String>,
}

#[derive(Deserialize)]
struct Head {
    #[serde(rename = "ref")]
    branch: String,
    repo: Option<Repository>,
}

#[derive(Deserialize)]
struct Repository {
    full_name: String,
}

pub fn load(root: &Path) -> io::Result<Option<Progress>> {
    let Some(repository) = origin_repository(root)? else {
        return Ok(None);
    };
    eprintln!("Reading GitHub progress…");
    read_progress(&repository).map(Some)
}

fn origin_repository(root: &Path) -> io::Result<Option<String>> {
    if !root.join(".git").exists() {
        return Ok(None);
    }
    let origin = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(root)
        .output()?;
    if !origin.status.success() {
        return Ok(None);
    }
    let origin = String::from_utf8_lossy(&origin.stdout);
    Ok(repository_from_origin(&origin)
        .filter(|repository| !repository.eq_ignore_ascii_case(ORIGINAL_WORKSHOP))
        .map(str::to_owned))
}

fn repository_from_origin(origin: &str) -> Option<&str> {
    let origin = origin.trim().trim_end_matches('/');
    let path = if let Some(https) = origin.strip_prefix("https://") {
        let (authority, path) = https.split_once('/')?;
        let host = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        host.eq_ignore_ascii_case("github.com").then_some(path)?
    } else {
        ["git@github.com:", "ssh://git@github.com/"]
            .into_iter()
            .find_map(|prefix| origin.strip_prefix(prefix))?
    };
    let repository = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = repository.split_once('/')?;
    let valid = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    };
    (valid(owner) && valid(name)).then_some(repository)
}

fn read_progress(repository: &str) -> io::Result<Progress> {
    let token = github_token();
    let mut statuses = [Status::ToDo; DAY_COUNT];
    for page in 1.. {
        let pulls = fetch_page(repository, page, token.as_deref())?;
        apply_pulls(&mut statuses, repository, &pulls);
        if pulls.len() < PER_PAGE {
            break;
        }
    }
    Ok(Progress::from_github(repository.to_owned(), statuses))
}

fn github_token() -> Option<String> {
    let usable_token = |value: String| {
        let token = value.trim();
        (!token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic()))
            .then(|| token.to_owned())
    };
    env::var("GITHUB_TOKEN")
        .ok()
        .and_then(usable_token)
        .or_else(|| {
            let output = Command::new("gh")
                .args(["auth", "token", "--hostname", "github.com"])
                .env("GH_PROMPT_DISABLED", "1")
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            usable_token(String::from_utf8(output.stdout).ok()?)
        })
}

fn fetch_page(repository: &str, page: usize, token: Option<&str>) -> io::Result<Vec<PullRequest>> {
    let url = format!(
        "https://api.github.com/repos/{repository}/pulls?state=all&base=main&per_page={PER_PAGE}&page={page}"
    );
    let mut curl = Command::new("curl");
    curl.args([
        "--disable",
        "--silent",
        "--connect-timeout",
        "5",
        "--max-time",
        "15",
        "--header",
        "Accept: application/vnd.github+json",
        "--user-agent",
        "Christmas2026_WiR workshop tracker",
        "--write-out",
        "\n%{http_code}",
    ]);
    if token.is_some() {
        curl.args(["--header", "@-"]).stdin(Stdio::piped());
    } else {
        curl.stdin(Stdio::null());
    }
    let mut request = curl
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| io::Error::new(error.kind(), format!("Could not start curl ({error})")))?;
    let authorization = token.map(|token| {
        let mut headers = request.stdin.take().expect("piped curl headers");
        writeln!(headers, "Authorization: Bearer {token}")
    });
    let response = request.wait_with_output()?;
    if !response.status.success() {
        let message = match response.status.code() {
            Some(6) => "Could not resolve GitHub".to_owned(),
            Some(7) => "Could not connect to GitHub".to_owned(),
            Some(28) => "GitHub request timed out".to_owned(),
            Some(code) => format!("GitHub request failed (curl {code})"),
            None => "GitHub request ended early".to_owned(),
        };
        return Err(io::Error::other(message));
    }
    authorization.transpose()?;
    parse_response(&response.stdout)
}

fn parse_response(output: &[u8]) -> io::Result<Vec<PullRequest>> {
    let mut parts = output.rsplitn(2, |byte| *byte == b'\n');
    let status = parts
        .next()
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.parse::<u16>().ok());
    let (Some(status), Some(body)) = (status, parts.next()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "GitHub response omitted its HTTP status",
        ));
    };
    if !(200..300).contains(&status) {
        return Err(response_error(status, body));
    }
    serde_json::from_slice(body).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "GitHub returned invalid pull request data",
        )
    })
}

fn response_error(status: u16, body: &[u8]) -> io::Error {
    #[derive(Deserialize)]
    struct ApiError {
        message: String,
    }

    let (reason, hint) = match status {
        300..=399 => ("redirected the request", ". Update origin."),
        401 => ("rejected the token", ""),
        403 if serde_json::from_slice::<ApiError>(body)
            .is_ok_and(|error| error.message.to_ascii_lowercase().contains("rate limit")) =>
        {
            ("rate limit reached", "")
        }
        403 => ("denied access", ""),
        404 => ("repository missing or private", ""),
        429 => ("rate limit reached", ""),
        _ => ("request failed", ""),
    };
    io::Error::other(format!("GitHub {reason} (HTTP {status}){hint}"))
}

fn apply_pulls(statuses: &mut [Status; DAY_COUNT], repository: &str, pulls: &[PullRequest]) {
    for pull in pulls {
        if !pull
            .head
            .repo
            .as_ref()
            .is_some_and(|head| head.full_name.eq_ignore_ascii_case(repository))
        {
            continue;
        }
        let Some(day) = day_index(&pull.head.branch) else {
            continue;
        };
        if pull.merged_at.is_some() {
            statuses[day] = Status::Complete;
        } else if pull.state == "open" && statuses[day] == Status::ToDo {
            statuses[day] = Status::InProgress;
        }
    }
}

fn day_index(branch: &str) -> Option<usize> {
    let day = branch.strip_prefix("day-")?;
    if day.len() != 2 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let day = day.parse().ok()?;
    (1..=DAY_COUNT).contains(&day).then(|| day - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORK: &str = "learner/workshop";

    #[test]
    fn recognizes_the_fork_in_standard_git_origins() {
        for origin in [
            format!("https://github.com/{FORK}.git\n"),
            format!("https://fixture-token@github.com/{FORK}.git"),
            format!("https://fixture-user:fixture-secret@github.com/{FORK}.git"),
            format!("git@github.com:{FORK}.git"),
            format!("ssh://git@github.com/{FORK}"),
        ] {
            assert_eq!(repository_from_origin(&origin), Some(FORK));
        }
        for origin in [
            format!("https://example.org/{FORK}.git"),
            format!("https://github.com@elsewhere.example/{FORK}.git"),
            format!("https://github.com/{FORK}/pull/5"),
            "https://github.com/learner/..".to_owned(),
        ] {
            assert_eq!(repository_from_origin(&origin), None);
        }
    }

    #[test]
    #[ignore = "requires GITHUB_REPO_REMOTE_ORIGIN"]
    fn recognizes_the_configured_git_origin() {
        let origin = env::var("GITHUB_REPO_REMOTE_ORIGIN")
            .expect("set GITHUB_REPO_REMOTE_ORIGIN to a GitHub remote URL");
        assert!(
            repository_from_origin(&origin).is_some(),
            "GITHUB_REPO_REMOTE_ORIGIN must be a GitHub remote URL"
        );
    }

    #[test]
    fn skips_github_progress_for_the_original_workshop_checkout() {
        let checkout = git_checkout(&[(
            "remote.origin.url",
            "https://github.com/carolinemorton/christmas2026_wir.git",
        )]);

        assert_eq!(origin_repository(checkout.path()).unwrap(), None);
    }

    #[test]
    fn parses_pulls_before_the_http_status() {
        assert!(parse_response(b"[]\n200").unwrap().is_empty());
    }

    #[test]
    fn distinguishes_rate_limits_and_other_github_errors() {
        for (status, body, expected) in [
            (
                403,
                r#"{"message":"API rate limit exceeded for 192.0.2.1"}"#,
                "GitHub rate limit reached (HTTP 403)",
            ),
            (
                403,
                r#"{"message":"You have exceeded a secondary rate limit"}"#,
                "GitHub rate limit reached (HTTP 403)",
            ),
            (429, "{}", "GitHub rate limit reached (HTTP 429)"),
            (401, "{}", "GitHub rejected the token (HTTP 401)"),
            (403, "{}", "GitHub denied access (HTTP 403)"),
            (404, "{}", "GitHub repository missing or private (HTTP 404)"),
            (
                301,
                "Moved Permanently",
                "GitHub redirected the request (HTTP 301). Update origin.",
            ),
        ] {
            let response = format!("{body}\n{status}");
            let error = parse_response(response.as_bytes())
                .err()
                .expect("expected a GitHub HTTP error");
            assert_eq!(error.to_string(), expected);
        }
    }

    #[test]
    fn chooses_the_first_fetch_url_when_origin_has_multiple_urls() {
        let checkout = git_checkout(&[
            (
                "remote.origin.url",
                "https://github.com/member/workshop.git",
            ),
            (
                "remote.origin.url",
                "https://github.com/mirror/workshop.git",
            ),
        ]);

        assert_eq!(
            origin_repository(checkout.path()).unwrap().as_deref(),
            Some("member/workshop")
        );
    }

    #[test]
    fn resolves_origin_aliases_with_git_rewrite_rules() {
        let checkout = git_checkout(&[
            ("remote.origin.url", "workshop:member/workshop.git"),
            ("url.https://github.com/.insteadOf", "workshop:"),
        ]);

        assert_eq!(
            origin_repository(checkout.path()).unwrap().as_deref(),
            Some("member/workshop")
        );
    }

    fn git_checkout(config: &[(&str, &str)]) -> tempfile::TempDir {
        let checkout = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .args(args)
                .current_dir(checkout.path())
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        git(&["init", "--quiet"]);
        for &(key, value) in config {
            git(&["config", "--local", "--add", key, value]);
        }
        checkout
    }

    #[test]
    fn counts_only_open_or_merged_day_pulls_from_the_fork() {
        let merged = Some("2026-12-06T17:00:00Z");
        let day_branch = |day| format!("day-{day:02}");
        let mut fixtures: Vec<_> = (1..=DAY_COUNT)
            .map(|day| {
                let (repo, state, merged_at) = match day {
                    1 => (FORK, "closed", merged),
                    2 => (FORK, "open", None),
                    4 => ("someone/workshop", "closed", merged),
                    _ => (FORK, "closed", None),
                };
                (day_branch(day), repo, state, merged_at)
            })
            .collect();
        fixtures.extend([
            (day_branch(1), FORK, "open", None),
            (format!("{}-fix", day_branch(5)), FORK, "closed", merged),
            (day_branch(0), FORK, "closed", merged),
            (day_branch(DAY_COUNT + 1), FORK, "closed", merged),
            (day_branch(DAY_COUNT), FORK, "open", None),
            (day_branch(DAY_COUNT), FORK, "closed", merged),
        ]);

        let response = fixtures
            .into_iter()
            .map(|(branch, repo, state, merged_at)| {
                serde_json::json!({
                    "head": {"ref": branch, "repo": {"full_name": repo}},
                    "state": state,
                    "merged_at": merged_at
                })
            })
            .collect();
        let pulls: Vec<PullRequest> =
            serde_json::from_value(serde_json::Value::Array(response)).unwrap();
        let mut statuses = [Status::ToDo; DAY_COUNT];
        let (first_page, second_page) = pulls.split_at(DAY_COUNT);
        apply_pulls(&mut statuses, FORK, first_page);
        apply_pulls(&mut statuses, FORK, second_page);
        let mut expected = [Status::ToDo; DAY_COUNT];
        expected[0] = Status::Complete;
        expected[1] = Status::InProgress;
        expected[DAY_COUNT - 1] = Status::Complete;
        assert_eq!(statuses, expected);
    }
}
