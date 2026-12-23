/**
 * @generated SignedSource<<f4a5b7a20f1d5040c41f7080d263f4a3>>
 * @lightSyntaxTransform
 */

/* tslint:disable */
/* eslint-disable */
// @ts-nocheck

import { ConcreteRequest } from 'relay-runtime';
export type Query$variables = Record<PropertyKey, never>;
export type Query$data = {
  readonly hello: string;
};
export type Query = {
  response: Query$data;
  variables: Query$variables;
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
    "name": "Query",
    "selections": (v0/*:: as any*/),
    "type": "Query",
    "abstractKey": null
  },
  "kind": "Request",
  "operation": {
    "argumentDefinitions": [],
    "kind": "Operation",
    "name": "Query",
    "selections": (v0/*:: as any*/)
  },
  "params": {
    "cacheID": "bec9397b40a5260932624e4c4d7f6e8e",
    "id": null,
    "metadata": {},
    "name": "Query",
    "operationKind": "query",
    "text": "query Query {\n  hello\n}\n"
  }
};
})();

(node as any).hash = "cc5faca522b664e679366b902f43f031";

export default node;
