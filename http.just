http_get_candidates:
    #!/usr/bin/env nu
    (http get --allow-errors
    $'http://localhost:3000/api/v1/voting/v1/candidates'
    --headers [Content-Type application/json]
    | to json)

http_winner:
    #!/usr/bin/env nu
    (http get --allow-errors
    $'http://localhost:3000/api/v1/voting/v1/winner'
    --headers [Content-Type application/json]
    | to json)

http_add_candidate_1:
    #!/usr/bin/env nu
    (http post --allow-errors
    $'http://localhost:3000/api/v1/voting/v1/candidates'
    --headers [Content-Type application/json]
    '{"name":"testName1"}'
    | to json)

http_add_candidate_2:
    #!/usr/bin/env nu
    (http post --allow-errors
    $'http://localhost:3000/api/v1/voting/v1/candidates'
    --headers [Content-Type application/json]
    '{"name":"testName2"}'
    | to json)

http_vote_candidate_2:
    #!/usr/bin/env nu
    (http post --allow-errors
    $'http://localhost:3000/api/v1/voting/v1/vote'
    --headers [Content-Type application/json]
    '{"candidate_idx":1, "voter":"0xa0Ee7A142d267C1f36714E4a8F75612F20a79720"}'
    | to json)
