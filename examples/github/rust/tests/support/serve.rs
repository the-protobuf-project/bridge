// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

//! The bridge of every service of GitHub's API, as one set of routes.

/// Adds one service's bridge to the routes.
macro_rules! serve {
    ($b:ident, $client:ident, $($package:ident, $server:ident, $name:ident, $bridge:ident;)*) => {
        $($b.add_service(github::github::$package::v1::$server::$name::new(
            github::bridge::$bridge::new($client.clone()),
        ));)*
    };
}

pub fn routes(client: &github_sdk::Client) -> tonic::service::Routes {
    let mut b = tonic::service::Routes::builder();
    serve! { b, client,
        actions, actions_service_server, ActionsServiceServer, ActionsServiceBridge;
        activity, activity_service_server, ActivityServiceServer, ActivityServiceBridge;
        agent_automations, agent_automations_service_server, AgentAutomationsServiceServer, AgentAutomationsServiceBridge;
        agent_tasks, agent_tasks_service_server, AgentTasksServiceServer, AgentTasksServiceBridge;
        agents, agents_service_server, AgentsServiceServer, AgentsServiceBridge;
        apps, apps_service_server, AppsServiceServer, AppsServiceBridge;
        billing, billing_service_server, BillingServiceServer, BillingServiceBridge;
        campaigns, campaigns_service_server, CampaignsServiceServer, CampaignsServiceBridge;
        checks, checks_service_server, ChecksServiceServer, ChecksServiceBridge;
        classroom, classroom_service_server, ClassroomServiceServer, ClassroomServiceBridge;
        code_quality, code_quality_service_server, CodeQualityServiceServer, CodeQualityServiceBridge;
        code_scanning, code_scanning_service_server, CodeScanningServiceServer, CodeScanningServiceBridge;
        code_security, code_security_service_server, CodeSecurityServiceServer, CodeSecurityServiceBridge;
        codes_of_conduct, codes_of_conduct_service_server, CodesOfConductServiceServer, CodesOfConductServiceBridge;
        codespaces, codespaces_service_server, CodespacesServiceServer, CodespacesServiceBridge;
        copilot_spaces, copilot_spaces_service_server, CopilotSpacesServiceServer, CopilotSpacesServiceBridge;
        copilot, copilot_service_server, CopilotServiceServer, CopilotServiceBridge;
        credentials, credentials_service_server, CredentialsServiceServer, CredentialsServiceBridge;
        dependabot, dependabot_service_server, DependabotServiceServer, DependabotServiceBridge;
        dependency_graph, dependency_graph_service_server, DependencyGraphServiceServer, DependencyGraphServiceBridge;
        emojis, emojis_service_server, EmojisServiceServer, EmojisServiceBridge;
        gists, gists_service_server, GistsServiceServer, GistsServiceBridge;
        git, git_service_server, GitServiceServer, GitServiceBridge;
        gitignore, gitignore_service_server, GitignoreServiceServer, GitignoreServiceBridge;
        hosted_compute, hosted_compute_service_server, HostedComputeServiceServer, HostedComputeServiceBridge;
        interactions, interactions_service_server, InteractionsServiceServer, InteractionsServiceBridge;
        issues, issues_service_server, IssuesServiceServer, IssuesServiceBridge;
        licenses, licenses_service_server, LicensesServiceServer, LicensesServiceBridge;
        markdown, markdown_service_server, MarkdownServiceServer, MarkdownServiceBridge;
        meta, meta_service_server, MetaServiceServer, MetaServiceBridge;
        migrations, migrations_service_server, MigrationsServiceServer, MigrationsServiceBridge;
        oidc, oidc_service_server, OidcServiceServer, OidcServiceBridge;
        orgs, orgs_service_server, OrgsServiceServer, OrgsServiceBridge;
        packages, packages_service_server, PackagesServiceServer, PackagesServiceBridge;
        private_registries, private_registries_service_server, PrivateRegistriesServiceServer, PrivateRegistriesServiceBridge;
        projects, projects_service_server, ProjectsServiceServer, ProjectsServiceBridge;
        pulls, pulls_service_server, PullsServiceServer, PullsServiceBridge;
        rate_limit, rate_limit_service_server, RateLimitServiceServer, RateLimitServiceBridge;
        reactions, reactions_service_server, ReactionsServiceServer, ReactionsServiceBridge;
        repos, repos_service_server, ReposServiceServer, ReposServiceBridge;
        search, search_service_server, SearchServiceServer, SearchServiceBridge;
        secret_scanning, secret_scanning_service_server, SecretScanningServiceServer, SecretScanningServiceBridge;
        security_advisories, security_advisories_service_server, SecurityAdvisoriesServiceServer, SecurityAdvisoriesServiceBridge;
        teams, teams_service_server, TeamsServiceServer, TeamsServiceBridge;
        users, users_service_server, UsersServiceServer, UsersServiceBridge;
    }
    b.routes()
}
