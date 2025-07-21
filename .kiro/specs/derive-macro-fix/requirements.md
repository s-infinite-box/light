# Requirements Document

## Introduction

This feature addresses compilation errors in the DeriveLightModel derive macro implementation. The macro currently generates code that fails to compile due to several issues: visibility qualifiers in trait implementations, type mismatches in return values, and serialization constraints not being met.

## Requirements

### Requirement 1

**User Story:** As a developer using the DeriveLightModel derive macro, I want the generated code to compile successfully without visibility qualifier errors, so that I can use the macro in my Rust projects.

#### Acceptance Criteria

1. WHEN the DeriveLightModel macro is applied to a struct THEN the generated trait implementations SHALL NOT include visibility qualifiers
2. WHEN the macro generates Default trait implementation THEN it SHALL use the correct syntax without pub qualifier
3. WHEN compilation is attempted THEN there SHALL be no "visibility qualifiers are not permitted here" errors

### Requirement 2

**User Story:** As a developer using the DeriveLightModel derive macro, I want the delete method to return the correct type, so that the generated code matches the expected function signature.

#### Acceptance Criteria

1. WHEN the delete method is generated THEN it SHALL return Result<sea_orm::DeleteResult, DbErr> directly
2. WHEN the delete method calls CommonResponse::from_result THEN it SHALL be removed and replaced with direct result return
3. WHEN compilation is attempted THEN there SHALL be no type mismatch errors between CommonResponse and Result types

### Requirement 3

**User Story:** As a developer using the DeriveLightModel derive macro, I want the generated code to handle serialization constraints properly, so that all types used with CommonResponse implement the required traits.

#### Acceptance Criteria

1. WHEN DeleteResult is used with CommonResponse THEN the code SHALL extract the rows_affected field which implements Serialize
2. WHEN the macro generates delete functionality THEN it SHALL use u64 (rows_affected) instead of DeleteResult for serializable responses
3. WHEN compilation is attempted THEN there SHALL be no "trait bound not satisfied" errors for Serialize

### Requirement 4

**User Story:** As a developer using the DeriveLightModel derive macro, I want unused imports to be cleaned up, so that the generated code follows Rust best practices and doesn't produce warnings.

#### Acceptance Criteria

1. WHEN the macro generates code THEN it SHALL only import types that are actually used
2. WHEN Delete, DeleteMany, and DeleteResult are not needed THEN they SHALL NOT be imported
3. WHEN compilation is attempted THEN there SHALL be no unused import warnings