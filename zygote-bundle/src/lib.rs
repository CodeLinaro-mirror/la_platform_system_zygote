//
// Copyright (C) 2026 The Android Open-Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Bundle of dependencies for Zygote.  This is added to ensure that the
//! `zygote_next` executable and the species library refer to the same Zygote
//! implementation.  This avoids duplicating code and is necessary to ensure
//! that code that requires shared state (e.g. logging) behaves appropriately.
//! This approach only works on Android devices (where we can guarantee that
//! the Rust versions match), so host executables have to pay the extra size
//! cost and ensure that the duplicate code objects are handled appropriate
//! (e.g. initialize both copies of the logging crate).
