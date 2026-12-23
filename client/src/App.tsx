import type { HelloQuery } from "./__generated__/HelloQuery.graphql";

import { graphql, useLazyLoadQuery } from "react-relay";

export default function App() {
  const data = useLazyLoadQuery<HelloQuery>(
    graphql`
      query HelloQuery {
        hello
      }
    `,
    {}
  );

  const hello = data?.hello;

  return (
    <div>
      { hello }
    </div>
  );
}

