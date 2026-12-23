/**
 * @generated SignedSource<<c6d6052904f4ab9dd5e818f031c9bda7>>
 * @lightSyntaxTransform
 */

/* tslint:disable */
/* eslint-disable */
// @ts-nocheck

import { ConcreteRequest } from 'relay-runtime';
export type HelloQuery$variables = Record<PropertyKey, never>;
export type HelloQuery$data = {
  readonly hello: string;
};
export type HelloQuery = {
  response: HelloQuery$data;
  variables: HelloQuery$variables;
};

const node: ConcreteRequest = (function(){
var v0 = [
  {
    "alias": null,
    "args": null,
    "kind": "ScalarField",
    "name": "hello",
    "storageKey": null
  }
];
return {
  "fragment": {
    "argumentDefinitions": [],
    "kind": "Fragment",
    "metadata": null,
    "name": "HelloQuery",
    "selections": (v0/*:: as any*/),
    "type": "Query",
    "abstractKey": null
  },
  "kind": "Request",
  "operation": {
    "argumentDefinitions": [],
    "kind": "Operation",
    "name": "HelloQuery",
    "selections": (v0/*:: as any*/)
  },
  "params": {
    "cacheID": "77fcfcd11b1dca0fbdddbadf00369b22",
    "id": null,
    "metadata": {},
    "name": "HelloQuery",
    "operationKind": "query",
    "text": "query HelloQuery {\n  hello\n}\n"
  }
};
})();

(node as any).hash = "7a65e58a5f2108e855f55246308323a3";

export default node;
