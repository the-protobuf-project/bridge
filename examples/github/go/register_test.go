// Copyright 2026 The Protobuf Project authors.
// SPDX-License-Identifier: Apache-2.0

package github_test

import (
	"google.golang.org/grpc"

	"example.com/github/gen/actions/v1/actionspbbridge"
	"example.com/github/gen/activity/v1/activitypbbridge"
	"example.com/github/gen/agent_automations/v1/agentautomationspbbridge"
	"example.com/github/gen/agent_tasks/v1/agenttaskspbbridge"
	"example.com/github/gen/agents/v1/agentspbbridge"
	"example.com/github/gen/apps/v1/appspbbridge"
	"example.com/github/gen/billing/v1/billingpbbridge"
	"example.com/github/gen/campaigns/v1/campaignspbbridge"
	"example.com/github/gen/checks/v1/checkspbbridge"
	"example.com/github/gen/classroom/v1/classroompbbridge"
	"example.com/github/gen/code_quality/v1/codequalitypbbridge"
	"example.com/github/gen/code_scanning/v1/codescanningpbbridge"
	"example.com/github/gen/code_security/v1/codesecuritypbbridge"
	"example.com/github/gen/codes_of_conduct/v1/codesofconductpbbridge"
	"example.com/github/gen/codespaces/v1/codespacespbbridge"
	"example.com/github/gen/copilot/v1/copilotpbbridge"
	"example.com/github/gen/copilot_spaces/v1/copilotspacespbbridge"
	"example.com/github/gen/credentials/v1/credentialspbbridge"
	"example.com/github/gen/dependabot/v1/dependabotpbbridge"
	"example.com/github/gen/dependency_graph/v1/dependencygraphpbbridge"
	"example.com/github/gen/emojis/v1/emojispbbridge"
	"example.com/github/gen/gists/v1/gistspbbridge"
	"example.com/github/gen/git/v1/gitpbbridge"
	"example.com/github/gen/gitignore/v1/gitignorepbbridge"
	"example.com/github/gen/hosted_compute/v1/hostedcomputepbbridge"
	"example.com/github/gen/interactions/v1/interactionspbbridge"
	"example.com/github/gen/issues/v1/issuespbbridge"
	"example.com/github/gen/licenses/v1/licensespbbridge"
	"example.com/github/gen/markdown/v1/markdownpbbridge"
	"example.com/github/gen/meta/v1/metapbbridge"
	"example.com/github/gen/migrations/v1/migrationspbbridge"
	"example.com/github/gen/oidc/v1/oidcpbbridge"
	"example.com/github/gen/orgs/v1/orgspbbridge"
	"example.com/github/gen/packages/v1/packagespbbridge"
	"example.com/github/gen/private_registries/v1/privateregistriespbbridge"
	"example.com/github/gen/projects/v1/projectspbbridge"
	"example.com/github/gen/pulls/v1/pullspbbridge"
	"example.com/github/gen/rate_limit/v1/ratelimitpbbridge"
	"example.com/github/gen/reactions/v1/reactionspbbridge"
	"example.com/github/gen/repos/v1/repospbbridge"
	"example.com/github/gen/search/v1/searchpbbridge"
	"example.com/github/gen/secret_scanning/v1/secretscanningpbbridge"
	"example.com/github/gen/security_advisories/v1/securityadvisoriespbbridge"
	"example.com/github/gen/teams/v1/teamspbbridge"
	"example.com/github/gen/users/v1/userspbbridge"
	"example.com/github/sdk"
)

// register adds the bridge of every service of GitHub's API to srv.
func register(srv *grpc.Server, client sdk.ClientWithResponsesInterface) {
	actionspbbridge.Register(srv, client)
	activitypbbridge.Register(srv, client)
	agentautomationspbbridge.Register(srv, client)
	agenttaskspbbridge.Register(srv, client)
	agentspbbridge.Register(srv, client)
	appspbbridge.Register(srv, client)
	billingpbbridge.Register(srv, client)
	campaignspbbridge.Register(srv, client)
	checkspbbridge.Register(srv, client)
	classroompbbridge.Register(srv, client)
	codequalitypbbridge.Register(srv, client)
	codescanningpbbridge.Register(srv, client)
	codesecuritypbbridge.Register(srv, client)
	codesofconductpbbridge.Register(srv, client)
	codespacespbbridge.Register(srv, client)
	copilotpbbridge.Register(srv, client)
	copilotspacespbbridge.Register(srv, client)
	credentialspbbridge.Register(srv, client)
	dependabotpbbridge.Register(srv, client)
	dependencygraphpbbridge.Register(srv, client)
	emojispbbridge.Register(srv, client)
	gistspbbridge.Register(srv, client)
	gitpbbridge.Register(srv, client)
	gitignorepbbridge.Register(srv, client)
	hostedcomputepbbridge.Register(srv, client)
	interactionspbbridge.Register(srv, client)
	issuespbbridge.Register(srv, client)
	licensespbbridge.Register(srv, client)
	markdownpbbridge.Register(srv, client)
	metapbbridge.Register(srv, client)
	migrationspbbridge.Register(srv, client)
	oidcpbbridge.Register(srv, client)
	orgspbbridge.Register(srv, client)
	packagespbbridge.Register(srv, client)
	privateregistriespbbridge.Register(srv, client)
	projectspbbridge.Register(srv, client)
	pullspbbridge.Register(srv, client)
	ratelimitpbbridge.Register(srv, client)
	reactionspbbridge.Register(srv, client)
	repospbbridge.Register(srv, client)
	searchpbbridge.Register(srv, client)
	secretscanningpbbridge.Register(srv, client)
	securityadvisoriespbbridge.Register(srv, client)
	teamspbbridge.Register(srv, client)
	userspbbridge.Register(srv, client)
}
