Requests are retried automatically, so a `409` can mean that the server already has this part, or its beginning. Call
`get_upload_status` and continue from its `offset`.
