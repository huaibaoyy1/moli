#![allow(dead_code, unused_variables)]

// Copyright 2018-2019 the Deno authors. All rights reserved. MIT license.
use fslock::LockFile;
use miniz_oxide::MZFlush;
use miniz_oxide::MZStatus;
use miniz_oxide::StreamResult;
use miniz_oxide::inflate::stream::InflateState;
use miniz_oxide::inflate::stream::inflate;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::io;
use std::io::Read;
use std::io::Seek;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use which::which;

#[path = "moli_build/moli_cxx.rs"]
mod moli_cxx;

include!("moli_build/bootstrap.rs");
include!("moli_build/artifacts.rs");
include!("moli_build/toolchain.rs");
include!("moli_build/tests.rs");
