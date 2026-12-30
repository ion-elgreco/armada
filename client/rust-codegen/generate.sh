#!/usr/bin/env bash
# Regenerate everything under crates/. Needs `buf` and a `trestle` built from the branch
# feat/codegen-python-nested-classes of open-lakehouse/trestle, and `protoc-gen-connect-rust` (`cargo install connectrpc-codegen@0.10.0`) on PATH, and the third-party protos in <repo>/proto (`mage BootstrapProto`).
set -euo pipefail
cd "$(dirname "$0")"

# The buf module: links to the four API protos and to the k8s protos they import. (`proto` is
# git-ignored at the repository root, so the links are made here.)
rm -rf proto
mkdir -p proto/pkg/api
for name in submit event job health; do
  ln -s "$PWD/../../pkg/api/$name.proto" "proto/pkg/api/$name.proto"
done
for package in k8s.io/api/core/v1 k8s.io/api/networking/v1 k8s.io/apimachinery/pkg/api/resource \
  k8s.io/apimachinery/pkg/apis/meta/v1 k8s.io/apimachinery/pkg/runtime \
  k8s.io/apimachinery/pkg/runtime/schema k8s.io/apimachinery/pkg/util/intstr; do
  mkdir -p "proto/$package"
  ln -s "$PWD/../../proto/$package/generated.proto" "proto/$package/generated.proto"
done

# Models (buffa) and service clients (connect-rust), from the real protos.
rm -f crates/armada-client/src/models/_gen/*.rs
buf generate
# google.api comes with the imports and is not used.
rm -f crates/armada-client/src/models/_gen/google.api.rs
buf generate --template buf.gen.connect.yaml
# Adapters, builders, root client and Python bindings (olai-codegen). The descriptor is passed
# in, so that trestle does not rewrite buf.gen.yaml or run buf itself.
descriptor=$(mktemp)
trap 'rm -f "$descriptor"' EXIT
buf build --type api.Submit --type api.QueueService --type api.RetryPolicyService --type api.Event --type api.Jobs -o "$descriptor"
trestle generate -c trestle.yaml --descriptors "$descriptor" --no-format
