// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package github_test

import (
	"google.golang.org/grpc"

	"example.com/github/gen/actions/v1"
	"example.com/github/gen/actions/v1/actionspbbridge"
	"example.com/github/gen/activity/v1"
	"example.com/github/gen/activity/v1/activitypbbridge"
	"example.com/github/gen/agent_automations/v1"
	"example.com/github/gen/agent_automations/v1/agentautomationspbbridge"
	"example.com/github/gen/agent_tasks/v1"
	"example.com/github/gen/agent_tasks/v1/agenttaskspbbridge"
	"example.com/github/gen/agents/v1"
	"example.com/github/gen/agents/v1/agentspbbridge"
	"example.com/github/gen/apps/v1"
	"example.com/github/gen/apps/v1/appspbbridge"
	"example.com/github/gen/billing/v1"
	"example.com/github/gen/billing/v1/billingpbbridge"
	"example.com/github/gen/campaigns/v1"
	"example.com/github/gen/campaigns/v1/campaignspbbridge"
	"example.com/github/gen/checks/v1"
	"example.com/github/gen/checks/v1/checkspbbridge"
	"example.com/github/gen/classroom/v1"
	"example.com/github/gen/classroom/v1/classroompbbridge"
	"example.com/github/gen/code_quality/v1"
	"example.com/github/gen/code_quality/v1/codequalitypbbridge"
	"example.com/github/gen/code_scanning/v1"
	"example.com/github/gen/code_scanning/v1/codescanningpbbridge"
	"example.com/github/gen/code_security/v1"
	"example.com/github/gen/code_security/v1/codesecuritypbbridge"
	"example.com/github/gen/codes_of_conduct/v1"
	"example.com/github/gen/codes_of_conduct/v1/codesofconductpbbridge"
	"example.com/github/gen/codespaces/v1"
	"example.com/github/gen/codespaces/v1/codespacespbbridge"
	"example.com/github/gen/copilot/v1"
	"example.com/github/gen/copilot/v1/copilotpbbridge"
	"example.com/github/gen/copilot_spaces/v1"
	"example.com/github/gen/copilot_spaces/v1/copilotspacespbbridge"
	"example.com/github/gen/credentials/v1"
	"example.com/github/gen/credentials/v1/credentialspbbridge"
	"example.com/github/gen/dependabot/v1"
	"example.com/github/gen/dependabot/v1/dependabotpbbridge"
	"example.com/github/gen/dependency_graph/v1"
	"example.com/github/gen/dependency_graph/v1/dependencygraphpbbridge"
	"example.com/github/gen/emojis/v1"
	"example.com/github/gen/emojis/v1/emojispbbridge"
	"example.com/github/gen/gists/v1"
	"example.com/github/gen/gists/v1/gistspbbridge"
	"example.com/github/gen/git/v1"
	"example.com/github/gen/git/v1/gitpbbridge"
	"example.com/github/gen/gitignore/v1"
	"example.com/github/gen/gitignore/v1/gitignorepbbridge"
	"example.com/github/gen/hosted_compute/v1"
	"example.com/github/gen/hosted_compute/v1/hostedcomputepbbridge"
	"example.com/github/gen/interactions/v1"
	"example.com/github/gen/interactions/v1/interactionspbbridge"
	"example.com/github/gen/issues/v1"
	"example.com/github/gen/issues/v1/issuespbbridge"
	"example.com/github/gen/licenses/v1"
	"example.com/github/gen/licenses/v1/licensespbbridge"
	"example.com/github/gen/markdown/v1"
	"example.com/github/gen/markdown/v1/markdownpbbridge"
	"example.com/github/gen/meta/v1"
	"example.com/github/gen/meta/v1/metapbbridge"
	"example.com/github/gen/migrations/v1"
	"example.com/github/gen/migrations/v1/migrationspbbridge"
	"example.com/github/gen/oidc/v1"
	"example.com/github/gen/oidc/v1/oidcpbbridge"
	"example.com/github/gen/orgs/v1"
	"example.com/github/gen/orgs/v1/orgspbbridge"
	"example.com/github/gen/packages/v1"
	"example.com/github/gen/packages/v1/packagespbbridge"
	"example.com/github/gen/private_registries/v1"
	"example.com/github/gen/private_registries/v1/privateregistriespbbridge"
	"example.com/github/gen/projects/v1"
	"example.com/github/gen/projects/v1/projectspbbridge"
	"example.com/github/gen/pulls/v1"
	"example.com/github/gen/pulls/v1/pullspbbridge"
	"example.com/github/gen/rate_limit/v1"
	"example.com/github/gen/rate_limit/v1/ratelimitpbbridge"
	"example.com/github/gen/reactions/v1"
	"example.com/github/gen/reactions/v1/reactionspbbridge"
	"example.com/github/gen/repos/v1"
	"example.com/github/gen/repos/v1/repospbbridge"
	"example.com/github/gen/search/v1"
	"example.com/github/gen/search/v1/searchpbbridge"
	"example.com/github/gen/secret_scanning/v1"
	"example.com/github/gen/secret_scanning/v1/secretscanningpbbridge"
	"example.com/github/gen/security_advisories/v1"
	"example.com/github/gen/security_advisories/v1/securityadvisoriespbbridge"
	"example.com/github/gen/teams/v1"
	"example.com/github/gen/teams/v1/teamspbbridge"
	"example.com/github/gen/users/v1"
	"example.com/github/gen/users/v1/userspbbridge"
	"example.com/github/sdk"
)

// register adds the bridge of every service of GitHub's API to srv.
func register(srv *grpc.Server, client sdk.ClientWithResponsesInterface) {
	actionspb.RegisterActionsServiceServer(srv, actionspbbridge.NewActionsServiceBridge(client))
	activitypb.RegisterActivityServiceServer(srv, activitypbbridge.NewActivityServiceBridge(client))
	agentautomationspb.RegisterAgentAutomationsServiceServer(srv, agentautomationspbbridge.NewAgentAutomationsServiceBridge(client))
	agenttaskspb.RegisterAgentTasksServiceServer(srv, agenttaskspbbridge.NewAgentTasksServiceBridge(client))
	agentspb.RegisterAgentsServiceServer(srv, agentspbbridge.NewAgentsServiceBridge(client))
	appspb.RegisterAppsServiceServer(srv, appspbbridge.NewAppsServiceBridge(client))
	billingpb.RegisterBillingServiceServer(srv, billingpbbridge.NewBillingServiceBridge(client))
	campaignspb.RegisterCampaignsServiceServer(srv, campaignspbbridge.NewCampaignsServiceBridge(client))
	checkspb.RegisterChecksServiceServer(srv, checkspbbridge.NewChecksServiceBridge(client))
	classroompb.RegisterClassroomServiceServer(srv, classroompbbridge.NewClassroomServiceBridge(client))
	codequalitypb.RegisterCodeQualityServiceServer(srv, codequalitypbbridge.NewCodeQualityServiceBridge(client))
	codescanningpb.RegisterCodeScanningServiceServer(srv, codescanningpbbridge.NewCodeScanningServiceBridge(client))
	codesecuritypb.RegisterCodeSecurityServiceServer(srv, codesecuritypbbridge.NewCodeSecurityServiceBridge(client))
	codesofconductpb.RegisterCodesOfConductServiceServer(srv, codesofconductpbbridge.NewCodesOfConductServiceBridge(client))
	codespacespb.RegisterCodespacesServiceServer(srv, codespacespbbridge.NewCodespacesServiceBridge(client))
	copilotspacespb.RegisterCopilotSpacesServiceServer(srv, copilotspacespbbridge.NewCopilotSpacesServiceBridge(client))
	copilotpb.RegisterCopilotServiceServer(srv, copilotpbbridge.NewCopilotServiceBridge(client))
	credentialspb.RegisterCredentialsServiceServer(srv, credentialspbbridge.NewCredentialsServiceBridge(client))
	dependabotpb.RegisterDependabotServiceServer(srv, dependabotpbbridge.NewDependabotServiceBridge(client))
	dependencygraphpb.RegisterDependencyGraphServiceServer(srv, dependencygraphpbbridge.NewDependencyGraphServiceBridge(client))
	emojispb.RegisterEmojisServiceServer(srv, emojispbbridge.NewEmojisServiceBridge(client))
	gistspb.RegisterGistsServiceServer(srv, gistspbbridge.NewGistsServiceBridge(client))
	gitpb.RegisterGitServiceServer(srv, gitpbbridge.NewGitServiceBridge(client))
	gitignorepb.RegisterGitignoreServiceServer(srv, gitignorepbbridge.NewGitignoreServiceBridge(client))
	hostedcomputepb.RegisterHostedComputeServiceServer(srv, hostedcomputepbbridge.NewHostedComputeServiceBridge(client))
	interactionspb.RegisterInteractionsServiceServer(srv, interactionspbbridge.NewInteractionsServiceBridge(client))
	issuespb.RegisterIssuesServiceServer(srv, issuespbbridge.NewIssuesServiceBridge(client))
	licensespb.RegisterLicensesServiceServer(srv, licensespbbridge.NewLicensesServiceBridge(client))
	markdownpb.RegisterMarkdownServiceServer(srv, markdownpbbridge.NewMarkdownServiceBridge(client))
	metapb.RegisterMetaServiceServer(srv, metapbbridge.NewMetaServiceBridge(client))
	migrationspb.RegisterMigrationsServiceServer(srv, migrationspbbridge.NewMigrationsServiceBridge(client))
	oidcpb.RegisterOidcServiceServer(srv, oidcpbbridge.NewOidcServiceBridge(client))
	orgspb.RegisterOrgsServiceServer(srv, orgspbbridge.NewOrgsServiceBridge(client))
	packagespb.RegisterPackagesServiceServer(srv, packagespbbridge.NewPackagesServiceBridge(client))
	privateregistriespb.RegisterPrivateRegistriesServiceServer(srv, privateregistriespbbridge.NewPrivateRegistriesServiceBridge(client))
	projectspb.RegisterProjectsServiceServer(srv, projectspbbridge.NewProjectsServiceBridge(client))
	pullspb.RegisterPullsServiceServer(srv, pullspbbridge.NewPullsServiceBridge(client))
	ratelimitpb.RegisterRateLimitServiceServer(srv, ratelimitpbbridge.NewRateLimitServiceBridge(client))
	reactionspb.RegisterReactionsServiceServer(srv, reactionspbbridge.NewReactionsServiceBridge(client))
	repospb.RegisterReposServiceServer(srv, repospbbridge.NewReposServiceBridge(client))
	searchpb.RegisterSearchServiceServer(srv, searchpbbridge.NewSearchServiceBridge(client))
	secretscanningpb.RegisterSecretScanningServiceServer(srv, secretscanningpbbridge.NewSecretScanningServiceBridge(client))
	securityadvisoriespb.RegisterSecurityAdvisoriesServiceServer(srv, securityadvisoriespbbridge.NewSecurityAdvisoriesServiceBridge(client))
	teamspb.RegisterTeamsServiceServer(srv, teamspbbridge.NewTeamsServiceBridge(client))
	userspb.RegisterUsersServiceServer(srv, userspbbridge.NewUsersServiceBridge(client))
}
