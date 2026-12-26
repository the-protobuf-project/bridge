# Bridge report

What protoc-gen-bridge generated, and what it left out and why.

## shop.v1.ShopService

| Method | Calls | Reads only | Generated | Switched on |
| --- | --- | --- | --- | --- |
| GetLimit | getLimit: GET /limit | yes | yes | yes |
| GetOwner | getOwner: GET /owner | yes | yes | yes |
| ListUsers | listUsers: GET /users | yes | yes | yes |
| GetStatus | getStatus: GET /status | yes | yes | yes |
| ListEvents | listEvents: GET /events | yes | yes | yes |
| ListStats | listStats: GET /stats | yes | yes | yes |
| GetErrors | getErrors: GET /errors | yes | yes | yes |

- GetLimit does not read the property reason.
- GetOwner reads only the property id of each User in its reply, for the resource name.
- ListUsers reads only the property id of each User in its reply, for the resource name.
- GetStatus does not convert, in its reply's shop.v1.Status: field note: the schema getStatus#reply has no property note.
- ListEvents does not convert, in its reply's shop.v1.Event: field owner: it is in a oneof, which the bridge does not fill.
- ListEvents does not convert, in its reply's shop.v1.Event: field owner_number: it is in a oneof, which the bridge does not fill.
- GetErrors does not read the property total.

A method that is generated and not switched on changes data and is not
listed under writes in bridge.yaml; it returns PERMISSION_DENIED.

## Messages
