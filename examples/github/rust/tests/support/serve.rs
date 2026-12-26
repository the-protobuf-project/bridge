// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The bridge of every service of GitHub's API, as one set of routes.

use github::bridge;

pub fn routes(client: &github_sdk::Client) -> tonic::service::Routes {
    let mut b = tonic::service::Routes::builder();
    bridge::register_github_actions_v1(&mut b, client);
    bridge::register_github_activity_v1(&mut b, client);
    bridge::register_github_agent_automations_v1(&mut b, client);
    bridge::register_github_agent_tasks_v1(&mut b, client);
    bridge::register_github_agents_v1(&mut b, client);
    bridge::register_github_apps_v1(&mut b, client);
    bridge::register_github_billing_v1(&mut b, client);
    bridge::register_github_campaigns_v1(&mut b, client);
    bridge::register_github_checks_v1(&mut b, client);
    bridge::register_github_classroom_v1(&mut b, client);
    bridge::register_github_code_quality_v1(&mut b, client);
    bridge::register_github_code_scanning_v1(&mut b, client);
    bridge::register_github_code_security_v1(&mut b, client);
    bridge::register_github_codes_of_conduct_v1(&mut b, client);
    bridge::register_github_codespaces_v1(&mut b, client);
    bridge::register_github_copilot_v1(&mut b, client);
    bridge::register_github_copilot_spaces_v1(&mut b, client);
    bridge::register_github_credentials_v1(&mut b, client);
    bridge::register_github_dependabot_v1(&mut b, client);
    bridge::register_github_dependency_graph_v1(&mut b, client);
    bridge::register_github_emojis_v1(&mut b, client);
    bridge::register_github_gists_v1(&mut b, client);
    bridge::register_github_git_v1(&mut b, client);
    bridge::register_github_gitignore_v1(&mut b, client);
    bridge::register_github_hosted_compute_v1(&mut b, client);
    bridge::register_github_interactions_v1(&mut b, client);
    bridge::register_github_issues_v1(&mut b, client);
    bridge::register_github_licenses_v1(&mut b, client);
    bridge::register_github_markdown_v1(&mut b, client);
    bridge::register_github_meta_v1(&mut b, client);
    bridge::register_github_migrations_v1(&mut b, client);
    bridge::register_github_oidc_v1(&mut b, client);
    bridge::register_github_orgs_v1(&mut b, client);
    bridge::register_github_packages_v1(&mut b, client);
    bridge::register_github_private_registries_v1(&mut b, client);
    bridge::register_github_projects_v1(&mut b, client);
    bridge::register_github_pulls_v1(&mut b, client);
    bridge::register_github_rate_limit_v1(&mut b, client);
    bridge::register_github_reactions_v1(&mut b, client);
    bridge::register_github_repos_v1(&mut b, client);
    bridge::register_github_search_v1(&mut b, client);
    bridge::register_github_secret_scanning_v1(&mut b, client);
    bridge::register_github_security_advisories_v1(&mut b, client);
    bridge::register_github_teams_v1(&mut b, client);
    bridge::register_github_users_v1(&mut b, client);
    b.routes()
}
