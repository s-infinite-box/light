#![feature(prelude_import)]
#[prelude_import]
use std::prelude::rust_2024::*;
#[macro_use]
extern crate std;
use axum::routing::get;
use axum::Router;
use light_macro::DeriveLightModel;
use sea_orm::entity::prelude::*;
use sea_orm::prelude::async_trait::async_trait;
use sea_orm::{DatabaseBackend, DeleteResult, QueryTrait, Statement, Unchanged};
use serde::{Deserialize, Serialize};
/// ## 测试Derive宏：DeriveLightModel
/// ### 查看生成的代码，包括sea-orm宏生成的代码，以及light_macro生成的代码
/// ```bash
/// cargo expand --test  test_expand_model > t.rs
/// ```
pub struct Entity;
#[automatically_derived]
impl ::core::marker::Copy for Entity {}
#[automatically_derived]
impl ::core::clone::Clone for Entity {
    #[inline]
    fn clone(&self) -> Entity {
        *self
    }
}
#[automatically_derived]
impl ::core::default::Default for Entity {
    #[inline]
    fn default() -> Entity {
        Entity {}
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for Entity {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Entity")
    }
}
#[automatically_derived]
impl sea_orm::entity::EntityTrait for Entity {
    type Model = Model;
    type ActiveModel = ActiveModel;
    type Column = Column;
    type PrimaryKey = PrimaryKey;
    type Relation = Relation;
}
#[automatically_derived]
impl sea_orm::Iden for Entity {
    fn unquoted(&self, s: &mut dyn std::fmt::Write) {
        s.write_fmt(format_args!("{0}", sea_orm::IdenStatic::as_str(self))).unwrap();
    }
}
#[automatically_derived]
impl sea_orm::IdenStatic for Entity {
    fn as_str(&self) -> &str {
        <Self as sea_orm::EntityName>::table_name(self)
    }
}
impl EntityName for Entity {
    fn table_name(&self) -> &str {
        "macro_test"
    }
}
pub enum PrimaryKey {
    Id,
}
#[automatically_derived]
impl ::core::marker::Copy for PrimaryKey {}
#[automatically_derived]
impl ::core::clone::Clone for PrimaryKey {
    #[inline]
    fn clone(&self) -> PrimaryKey {
        *self
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for PrimaryKey {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "Id")
    }
}
///An iterator over the variants of [PrimaryKey]
#[allow(missing_copy_implementations)]
pub struct PrimaryKeyIter {
    idx: usize,
    back_idx: usize,
    marker: ::core::marker::PhantomData<()>,
}
impl ::core::fmt::Debug for PrimaryKeyIter {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("PrimaryKeyIter").field("len", &self.len()).finish()
    }
}
impl PrimaryKeyIter {
    fn get(&self, idx: usize) -> ::core::option::Option<PrimaryKey> {
        match idx {
            0usize => ::core::option::Option::Some(PrimaryKey::Id),
            _ => ::core::option::Option::None,
        }
    }
}
impl sea_orm::strum::IntoEnumIterator for PrimaryKey {
    type Iterator = PrimaryKeyIter;
    fn iter() -> PrimaryKeyIter {
        PrimaryKeyIter {
            idx: 0,
            back_idx: 0,
            marker: ::core::marker::PhantomData,
        }
    }
}
impl Iterator for PrimaryKeyIter {
    type Item = PrimaryKey;
    fn next(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        self.nth(0)
    }
    fn size_hint(&self) -> (usize, ::core::option::Option<usize>) {
        let t = if self.idx + self.back_idx >= 1usize {
            0
        } else {
            1usize - self.idx - self.back_idx
        };
        (t, Some(t))
    }
    fn nth(&mut self, n: usize) -> ::core::option::Option<<Self as Iterator>::Item> {
        let idx = self.idx + n + 1;
        if idx + self.back_idx > 1usize {
            self.idx = 1usize;
            ::core::option::Option::None
        } else {
            self.idx = idx;
            PrimaryKeyIter::get(self, idx - 1)
        }
    }
}
impl ExactSizeIterator for PrimaryKeyIter {
    fn len(&self) -> usize {
        self.size_hint().0
    }
}
impl DoubleEndedIterator for PrimaryKeyIter {
    fn next_back(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        let back_idx = self.back_idx + 1;
        if self.idx + back_idx > 1usize {
            self.back_idx = 1usize;
            ::core::option::Option::None
        } else {
            self.back_idx = back_idx;
            PrimaryKeyIter::get(self, 1usize - self.back_idx)
        }
    }
}
impl ::core::iter::FusedIterator for PrimaryKeyIter {}
impl Clone for PrimaryKeyIter {
    fn clone(&self) -> PrimaryKeyIter {
        PrimaryKeyIter {
            idx: self.idx,
            back_idx: self.back_idx,
            marker: self.marker.clone(),
        }
    }
}
#[automatically_derived]
impl sea_orm::Iden for PrimaryKey {
    fn unquoted(&self, s: &mut dyn std::fmt::Write) {
        s.write_fmt(format_args!("{0}", sea_orm::IdenStatic::as_str(self))).unwrap();
    }
}
#[automatically_derived]
impl sea_orm::IdenStatic for PrimaryKey {
    fn as_str(&self) -> &str {
        match self {
            Self::Id => "id",
        }
    }
}
#[automatically_derived]
impl sea_orm::PrimaryKeyToColumn for PrimaryKey {
    type Column = Column;
    fn into_column(self) -> Self::Column {
        match self {
            Self::Id => Self::Column::Id,
        }
    }
    fn from_column(col: Self::Column) -> Option<Self> {
        match col {
            Self::Column::Id => Some(Self::Id),
            _ => None,
        }
    }
}
impl PrimaryKeyTrait for PrimaryKey {
    type ValueType = Uuid;
    fn auto_increment() -> bool {
        false
    }
}
pub struct Model {
    pub name: Option<String>,
    pub id: Uuid,
    pub created_date: DateTime,
    pub created_by: String,
    pub updated_date: DateTime,
    pub updated_by: String,
    pub is_delete: i32,
}
#[automatically_derived]
impl ::core::clone::Clone for Model {
    #[inline]
    fn clone(&self) -> Model {
        Model {
            name: ::core::clone::Clone::clone(&self.name),
            id: ::core::clone::Clone::clone(&self.id),
            created_date: ::core::clone::Clone::clone(&self.created_date),
            created_by: ::core::clone::Clone::clone(&self.created_by),
            updated_date: ::core::clone::Clone::clone(&self.updated_date),
            updated_by: ::core::clone::Clone::clone(&self.updated_by),
            is_delete: ::core::clone::Clone::clone(&self.is_delete),
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for Model {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        let names: &'static _ = &[
            "name",
            "id",
            "created_date",
            "created_by",
            "updated_date",
            "updated_by",
            "is_delete",
        ];
        let values: &[&dyn ::core::fmt::Debug] = &[
            &self.name,
            &self.id,
            &self.created_date,
            &self.created_by,
            &self.updated_date,
            &self.updated_by,
            &&self.is_delete,
        ];
        ::core::fmt::Formatter::debug_struct_fields_finish(f, "Model", names, values)
    }
}
#[automatically_derived]
impl ::core::marker::StructuralPartialEq for Model {}
#[automatically_derived]
impl ::core::cmp::PartialEq for Model {
    #[inline]
    fn eq(&self, other: &Model) -> bool {
        self.name == other.name && self.id == other.id
            && self.created_date == other.created_date
            && self.created_by == other.created_by
            && self.updated_date == other.updated_date
            && self.updated_by == other.updated_by && self.is_delete == other.is_delete
    }
}
#[automatically_derived]
impl sea_orm::FromQueryResult for Model {
    fn from_query_result(
        row: &sea_orm::QueryResult,
        pre: &str,
    ) -> std::result::Result<Self, sea_orm::DbErr> {
        Ok(Self {
            name: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::Name,
                        )
                        .into(),
                )?,
            id: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::Id,
                        )
                        .into(),
                )?,
            created_date: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::CreatedDate,
                        )
                        .into(),
                )?,
            created_by: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::CreatedBy,
                        )
                        .into(),
                )?,
            updated_date: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedDate,
                        )
                        .into(),
                )?,
            updated_by: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedBy,
                        )
                        .into(),
                )?,
            is_delete: row
                .try_get(
                    pre,
                    sea_orm::IdenStatic::as_str(
                            &<<Self as sea_orm::ModelTrait>::Entity as sea_orm::entity::EntityTrait>::Column::IsDelete,
                        )
                        .into(),
                )?,
        })
    }
}
#[automatically_derived]
impl sea_orm::ModelTrait for Model {
    type Entity = Entity;
    fn get(
        &self,
        c: <Self::Entity as sea_orm::entity::EntityTrait>::Column,
    ) -> sea_orm::Value {
        match c {
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::Name => {
                self.name.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::Id => {
                self.id.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::CreatedDate => {
                self.created_date.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::CreatedBy => {
                self.created_by.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedDate => {
                self.updated_date.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedBy => {
                self.updated_by.clone().into()
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::IsDelete => {
                self.is_delete.clone().into()
            }
            _ => {
                ::core::panicking::panic_fmt(
                    format_args!("field does not exist on Model"),
                );
            }
        }
    }
    fn set(
        &mut self,
        c: <Self::Entity as sea_orm::entity::EntityTrait>::Column,
        v: sea_orm::Value,
    ) {
        match c {
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::Name => {
                self.name = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::Id => {
                self.id = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::CreatedDate => {
                self.created_date = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::CreatedBy => {
                self.created_by = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedDate => {
                self.updated_date = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::UpdatedBy => {
                self.updated_by = v.unwrap();
            }
            <Self::Entity as sea_orm::entity::EntityTrait>::Column::IsDelete => {
                self.is_delete = v.unwrap();
            }
            _ => {
                ::core::panicking::panic_fmt(
                    format_args!("field does not exist on Model"),
                );
            }
        }
    }
}
/// Generated by sea-orm-macros
pub struct ActiveModel {
    /// Generated by sea-orm-macros
    pub name: sea_orm::ActiveValue<Option<String>>,
    /// Generated by sea-orm-macros
    pub id: sea_orm::ActiveValue<Uuid>,
    /// Generated by sea-orm-macros
    pub created_date: sea_orm::ActiveValue<DateTime>,
    /// Generated by sea-orm-macros
    pub created_by: sea_orm::ActiveValue<String>,
    /// Generated by sea-orm-macros
    pub updated_date: sea_orm::ActiveValue<DateTime>,
    /// Generated by sea-orm-macros
    pub updated_by: sea_orm::ActiveValue<String>,
    /// Generated by sea-orm-macros
    pub is_delete: sea_orm::ActiveValue<i32>,
}
#[automatically_derived]
impl ::core::clone::Clone for ActiveModel {
    #[inline]
    fn clone(&self) -> ActiveModel {
        ActiveModel {
            name: ::core::clone::Clone::clone(&self.name),
            id: ::core::clone::Clone::clone(&self.id),
            created_date: ::core::clone::Clone::clone(&self.created_date),
            created_by: ::core::clone::Clone::clone(&self.created_by),
            updated_date: ::core::clone::Clone::clone(&self.updated_date),
            updated_by: ::core::clone::Clone::clone(&self.updated_by),
            is_delete: ::core::clone::Clone::clone(&self.is_delete),
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for ActiveModel {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        let names: &'static _ = &[
            "name",
            "id",
            "created_date",
            "created_by",
            "updated_date",
            "updated_by",
            "is_delete",
        ];
        let values: &[&dyn ::core::fmt::Debug] = &[
            &self.name,
            &self.id,
            &self.created_date,
            &self.created_by,
            &self.updated_date,
            &self.updated_by,
            &&self.is_delete,
        ];
        ::core::fmt::Formatter::debug_struct_fields_finish(
            f,
            "ActiveModel",
            names,
            values,
        )
    }
}
#[automatically_derived]
impl ::core::marker::StructuralPartialEq for ActiveModel {}
#[automatically_derived]
impl ::core::cmp::PartialEq for ActiveModel {
    #[inline]
    fn eq(&self, other: &ActiveModel) -> bool {
        self.name == other.name && self.id == other.id
            && self.created_date == other.created_date
            && self.created_by == other.created_by
            && self.updated_date == other.updated_date
            && self.updated_by == other.updated_by && self.is_delete == other.is_delete
    }
}
#[automatically_derived]
impl std::default::Default for ActiveModel {
    fn default() -> Self {
        <Self as sea_orm::ActiveModelBehavior>::new()
    }
}
#[automatically_derived]
impl std::convert::From<Model> for ActiveModel {
    fn from(m: Model) -> Self {
        Self {
            name: sea_orm::ActiveValue::Unchanged(m.name),
            id: sea_orm::ActiveValue::Unchanged(m.id),
            created_date: sea_orm::ActiveValue::Unchanged(m.created_date),
            created_by: sea_orm::ActiveValue::Unchanged(m.created_by),
            updated_date: sea_orm::ActiveValue::Unchanged(m.updated_date),
            updated_by: sea_orm::ActiveValue::Unchanged(m.updated_by),
            is_delete: sea_orm::ActiveValue::Unchanged(m.is_delete),
        }
    }
}
#[automatically_derived]
impl sea_orm::IntoActiveModel<ActiveModel> for Model {
    fn into_active_model(self) -> ActiveModel {
        self.into()
    }
}
#[automatically_derived]
impl sea_orm::ActiveModelTrait for ActiveModel {
    type Entity = Entity;
    fn take(
        &mut self,
        c: <Self::Entity as sea_orm::EntityTrait>::Column,
    ) -> sea_orm::ActiveValue<sea_orm::Value> {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.name);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.id);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.created_date);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.created_by);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.updated_date);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.updated_by);
                value.into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                let mut value = sea_orm::ActiveValue::NotSet;
                std::mem::swap(&mut value, &mut self.is_delete);
                value.into_wrapped_value()
            }
            _ => sea_orm::ActiveValue::NotSet,
        }
    }
    fn get(
        &self,
        c: <Self::Entity as sea_orm::EntityTrait>::Column,
    ) -> sea_orm::ActiveValue<sea_orm::Value> {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => {
                self.name.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => {
                self.id.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                self.created_date.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                self.created_by.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                self.updated_date.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                self.updated_by.clone().into_wrapped_value()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                self.is_delete.clone().into_wrapped_value()
            }
            _ => sea_orm::ActiveValue::NotSet,
        }
    }
    fn set(
        &mut self,
        c: <Self::Entity as sea_orm::EntityTrait>::Column,
        v: sea_orm::Value,
    ) {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => {
                self.name = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => {
                self.id = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                self.created_date = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                self.created_by = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                self.updated_date = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                self.updated_by = sea_orm::ActiveValue::set(v.unwrap());
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                self.is_delete = sea_orm::ActiveValue::set(v.unwrap());
            }
            _ => {
                ::core::panicking::panic_fmt(
                    format_args!("This ActiveModel does not have this field"),
                );
            }
        }
    }
    fn not_set(&mut self, c: <Self::Entity as sea_orm::EntityTrait>::Column) {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => {
                self.name = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => {
                self.id = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                self.created_date = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                self.created_by = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                self.updated_date = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                self.updated_by = sea_orm::ActiveValue::NotSet;
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                self.is_delete = sea_orm::ActiveValue::NotSet;
            }
            _ => {}
        }
    }
    fn is_not_set(&self, c: <Self::Entity as sea_orm::EntityTrait>::Column) -> bool {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => {
                self.name.is_not_set()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => self.id.is_not_set(),
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                self.created_date.is_not_set()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                self.created_by.is_not_set()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                self.updated_date.is_not_set()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                self.updated_by.is_not_set()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                self.is_delete.is_not_set()
            }
            _ => {
                ::core::panicking::panic_fmt(
                    format_args!("This ActiveModel does not have this field"),
                );
            }
        }
    }
    fn default() -> Self {
        Self {
            name: sea_orm::ActiveValue::NotSet,
            id: sea_orm::ActiveValue::NotSet,
            created_date: sea_orm::ActiveValue::NotSet,
            created_by: sea_orm::ActiveValue::NotSet,
            updated_date: sea_orm::ActiveValue::NotSet,
            updated_by: sea_orm::ActiveValue::NotSet,
            is_delete: sea_orm::ActiveValue::NotSet,
        }
    }
    fn default_values() -> Self {
        use sea_orm::value::{
            DefaultActiveValue, DefaultActiveValueNone, DefaultActiveValueNotSet,
        };
        let mut default = <Self as sea_orm::ActiveModelTrait>::default();
        default.name = (&default.name).default_value();
        default.id = (&default.id).default_value();
        default.created_date = (&default.created_date).default_value();
        default.created_by = (&default.created_by).default_value();
        default.updated_date = (&default.updated_date).default_value();
        default.updated_by = (&default.updated_by).default_value();
        default.is_delete = (&default.is_delete).default_value();
        default
    }
    fn reset(&mut self, c: <Self::Entity as sea_orm::EntityTrait>::Column) {
        match c {
            <Self::Entity as sea_orm::EntityTrait>::Column::Name => self.name.reset(),
            <Self::Entity as sea_orm::EntityTrait>::Column::Id => self.id.reset(),
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedDate => {
                self.created_date.reset()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::CreatedBy => {
                self.created_by.reset()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedDate => {
                self.updated_date.reset()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::UpdatedBy => {
                self.updated_by.reset()
            }
            <Self::Entity as sea_orm::EntityTrait>::Column::IsDelete => {
                self.is_delete.reset()
            }
            _ => {
                ::core::panicking::panic_fmt(
                    format_args!("This ActiveModel does not have this field"),
                );
            }
        }
    }
}
#[automatically_derived]
impl std::convert::TryFrom<ActiveModel> for Model {
    type Error = sea_orm::DbErr;
    fn try_from(a: ActiveModel) -> Result<Self, sea_orm::DbErr> {
        if match a.name {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("name".to_owned()));
        }
        if match a.id {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("id".to_owned()));
        }
        if match a.created_date {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("created_date".to_owned()));
        }
        if match a.created_by {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("created_by".to_owned()));
        }
        if match a.updated_date {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("updated_date".to_owned()));
        }
        if match a.updated_by {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("updated_by".to_owned()));
        }
        if match a.is_delete {
            sea_orm::ActiveValue::NotSet => true,
            _ => false,
        } {
            return Err(sea_orm::DbErr::AttrNotSet("is_delete".to_owned()));
        }
        Ok(Self {
            name: a.name.into_value().unwrap().unwrap(),
            id: a.id.into_value().unwrap().unwrap(),
            created_date: a.created_date.into_value().unwrap().unwrap(),
            created_by: a.created_by.into_value().unwrap().unwrap(),
            updated_date: a.updated_date.into_value().unwrap().unwrap(),
            updated_by: a.updated_by.into_value().unwrap().unwrap(),
            is_delete: a.is_delete.into_value().unwrap().unwrap(),
        })
    }
}
#[automatically_derived]
impl sea_orm::TryIntoModel<Model> for ActiveModel {
    fn try_into_model(self) -> Result<Model, sea_orm::DbErr> {
        self.try_into()
    }
}
/// Generated by light_macros
pub struct TmpModel {
    pub name: Option<Option<String>>,
    pub id: Option<Uuid>,
    pub created_date: Option<DateTime>,
    pub created_by: Option<String>,
    pub updated_date: Option<DateTime>,
    pub updated_by: Option<String>,
    pub is_delete: Option<i32>,
}
#[automatically_derived]
impl ::core::clone::Clone for TmpModel {
    #[inline]
    fn clone(&self) -> TmpModel {
        TmpModel {
            name: ::core::clone::Clone::clone(&self.name),
            id: ::core::clone::Clone::clone(&self.id),
            created_date: ::core::clone::Clone::clone(&self.created_date),
            created_by: ::core::clone::Clone::clone(&self.created_by),
            updated_date: ::core::clone::Clone::clone(&self.updated_date),
            updated_by: ::core::clone::Clone::clone(&self.updated_by),
            is_delete: ::core::clone::Clone::clone(&self.is_delete),
        }
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for TmpModel {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        let names: &'static _ = &[
            "name",
            "id",
            "created_date",
            "created_by",
            "updated_date",
            "updated_by",
            "is_delete",
        ];
        let values: &[&dyn ::core::fmt::Debug] = &[
            &self.name,
            &self.id,
            &self.created_date,
            &self.created_by,
            &self.updated_date,
            &self.updated_by,
            &&self.is_delete,
        ];
        ::core::fmt::Formatter::debug_struct_fields_finish(f, "TmpModel", names, values)
    }
}
#[automatically_derived]
impl ::core::marker::StructuralPartialEq for TmpModel {}
#[automatically_derived]
impl ::core::cmp::PartialEq for TmpModel {
    #[inline]
    fn eq(&self, other: &TmpModel) -> bool {
        self.name == other.name && self.id == other.id
            && self.created_date == other.created_date
            && self.created_by == other.created_by
            && self.updated_date == other.updated_date
            && self.updated_by == other.updated_by && self.is_delete == other.is_delete
    }
}
#[automatically_derived]
impl ::core::cmp::Eq for TmpModel {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Option<Option<String>>>;
        let _: ::core::cmp::AssertParamIsEq<Option<Uuid>>;
        let _: ::core::cmp::AssertParamIsEq<Option<DateTime>>;
        let _: ::core::cmp::AssertParamIsEq<Option<String>>;
        let _: ::core::cmp::AssertParamIsEq<Option<DateTime>>;
        let _: ::core::cmp::AssertParamIsEq<Option<String>>;
        let _: ::core::cmp::AssertParamIsEq<Option<i32>>;
    }
}
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl _serde::Serialize for TmpModel {
        fn serialize<__S>(
            &self,
            __serializer: __S,
        ) -> _serde::__private::Result<__S::Ok, __S::Error>
        where
            __S: _serde::Serializer,
        {
            let mut __serde_state = _serde::Serializer::serialize_struct(
                __serializer,
                "TmpModel",
                false as usize + 1 + 1 + 1 + 1 + 1 + 1 + 1,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "name",
                &self.name,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "id",
                &self.id,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "created_date",
                &self.created_date,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "created_by",
                &self.created_by,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "updated_date",
                &self.updated_date,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "updated_by",
                &self.updated_by,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "is_delete",
                &self.is_delete,
            )?;
            _serde::ser::SerializeStruct::end(__serde_state)
        }
    }
};
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl<'de> _serde::Deserialize<'de> for TmpModel {
        fn deserialize<__D>(
            __deserializer: __D,
        ) -> _serde::__private::Result<Self, __D::Error>
        where
            __D: _serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            enum __Field {
                __field0,
                __field1,
                __field2,
                __field3,
                __field4,
                __field5,
                __field6,
                __ignore,
            }
            #[doc(hidden)]
            struct __FieldVisitor;
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                type Value = __Field;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private::Formatter,
                ) -> _serde::__private::fmt::Result {
                    _serde::__private::Formatter::write_str(
                        __formatter,
                        "field identifier",
                    )
                }
                fn visit_u64<__E>(
                    self,
                    __value: u64,
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        0u64 => _serde::__private::Ok(__Field::__field0),
                        1u64 => _serde::__private::Ok(__Field::__field1),
                        2u64 => _serde::__private::Ok(__Field::__field2),
                        3u64 => _serde::__private::Ok(__Field::__field3),
                        4u64 => _serde::__private::Ok(__Field::__field4),
                        5u64 => _serde::__private::Ok(__Field::__field5),
                        6u64 => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
                fn visit_str<__E>(
                    self,
                    __value: &str,
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        "name" => _serde::__private::Ok(__Field::__field0),
                        "id" => _serde::__private::Ok(__Field::__field1),
                        "created_date" => _serde::__private::Ok(__Field::__field2),
                        "created_by" => _serde::__private::Ok(__Field::__field3),
                        "updated_date" => _serde::__private::Ok(__Field::__field4),
                        "updated_by" => _serde::__private::Ok(__Field::__field5),
                        "is_delete" => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
                fn visit_bytes<__E>(
                    self,
                    __value: &[u8],
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        b"name" => _serde::__private::Ok(__Field::__field0),
                        b"id" => _serde::__private::Ok(__Field::__field1),
                        b"created_date" => _serde::__private::Ok(__Field::__field2),
                        b"created_by" => _serde::__private::Ok(__Field::__field3),
                        b"updated_date" => _serde::__private::Ok(__Field::__field4),
                        b"updated_by" => _serde::__private::Ok(__Field::__field5),
                        b"is_delete" => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
            }
            #[automatically_derived]
            impl<'de> _serde::Deserialize<'de> for __Field {
                #[inline]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> _serde::__private::Result<Self, __D::Error>
                where
                    __D: _serde::Deserializer<'de>,
                {
                    _serde::Deserializer::deserialize_identifier(
                        __deserializer,
                        __FieldVisitor,
                    )
                }
            }
            #[doc(hidden)]
            struct __Visitor<'de> {
                marker: _serde::__private::PhantomData<TmpModel>,
                lifetime: _serde::__private::PhantomData<&'de ()>,
            }
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                type Value = TmpModel;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private::Formatter,
                ) -> _serde::__private::fmt::Result {
                    _serde::__private::Formatter::write_str(
                        __formatter,
                        "struct TmpModel",
                    )
                }
                #[inline]
                fn visit_seq<__A>(
                    self,
                    mut __seq: __A,
                ) -> _serde::__private::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::SeqAccess<'de>,
                {
                    let __field0 = match _serde::de::SeqAccess::next_element::<
                        Option<Option<String>>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    0usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field1 = match _serde::de::SeqAccess::next_element::<
                        Option<Uuid>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    1usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field2 = match _serde::de::SeqAccess::next_element::<
                        Option<DateTime>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    2usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field3 = match _serde::de::SeqAccess::next_element::<
                        Option<String>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    3usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field4 = match _serde::de::SeqAccess::next_element::<
                        Option<DateTime>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    4usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field5 = match _serde::de::SeqAccess::next_element::<
                        Option<String>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    5usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field6 = match _serde::de::SeqAccess::next_element::<
                        Option<i32>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    6usize,
                                    &"struct TmpModel with 7 elements",
                                ),
                            );
                        }
                    };
                    _serde::__private::Ok(TmpModel {
                        name: __field0,
                        id: __field1,
                        created_date: __field2,
                        created_by: __field3,
                        updated_date: __field4,
                        updated_by: __field5,
                        is_delete: __field6,
                    })
                }
                #[inline]
                fn visit_map<__A>(
                    self,
                    mut __map: __A,
                ) -> _serde::__private::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::MapAccess<'de>,
                {
                    let mut __field0: _serde::__private::Option<
                        Option<Option<String>>,
                    > = _serde::__private::None;
                    let mut __field1: _serde::__private::Option<Option<Uuid>> = _serde::__private::None;
                    let mut __field2: _serde::__private::Option<Option<DateTime>> = _serde::__private::None;
                    let mut __field3: _serde::__private::Option<Option<String>> = _serde::__private::None;
                    let mut __field4: _serde::__private::Option<Option<DateTime>> = _serde::__private::None;
                    let mut __field5: _serde::__private::Option<Option<String>> = _serde::__private::None;
                    let mut __field6: _serde::__private::Option<Option<i32>> = _serde::__private::None;
                    while let _serde::__private::Some(__key) = _serde::de::MapAccess::next_key::<
                        __Field,
                    >(&mut __map)? {
                        match __key {
                            __Field::__field0 => {
                                if _serde::__private::Option::is_some(&__field0) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("name"),
                                    );
                                }
                                __field0 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<Option<String>>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field1 => {
                                if _serde::__private::Option::is_some(&__field1) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("id"),
                                    );
                                }
                                __field1 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<Uuid>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field2 => {
                                if _serde::__private::Option::is_some(&__field2) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "created_date",
                                        ),
                                    );
                                }
                                __field2 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<DateTime>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field3 => {
                                if _serde::__private::Option::is_some(&__field3) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "created_by",
                                        ),
                                    );
                                }
                                __field3 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<String>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field4 => {
                                if _serde::__private::Option::is_some(&__field4) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "updated_date",
                                        ),
                                    );
                                }
                                __field4 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<DateTime>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field5 => {
                                if _serde::__private::Option::is_some(&__field5) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "updated_by",
                                        ),
                                    );
                                }
                                __field5 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<String>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field6 => {
                                if _serde::__private::Option::is_some(&__field6) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "is_delete",
                                        ),
                                    );
                                }
                                __field6 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<i32>,
                                    >(&mut __map)?,
                                );
                            }
                            _ => {
                                let _ = _serde::de::MapAccess::next_value::<
                                    _serde::de::IgnoredAny,
                                >(&mut __map)?;
                            }
                        }
                    }
                    let __field0 = match __field0 {
                        _serde::__private::Some(__field0) => __field0,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("name")?
                        }
                    };
                    let __field1 = match __field1 {
                        _serde::__private::Some(__field1) => __field1,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("id")?
                        }
                    };
                    let __field2 = match __field2 {
                        _serde::__private::Some(__field2) => __field2,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("created_date")?
                        }
                    };
                    let __field3 = match __field3 {
                        _serde::__private::Some(__field3) => __field3,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("created_by")?
                        }
                    };
                    let __field4 = match __field4 {
                        _serde::__private::Some(__field4) => __field4,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("updated_date")?
                        }
                    };
                    let __field5 = match __field5 {
                        _serde::__private::Some(__field5) => __field5,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("updated_by")?
                        }
                    };
                    let __field6 = match __field6 {
                        _serde::__private::Some(__field6) => __field6,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("is_delete")?
                        }
                    };
                    _serde::__private::Ok(TmpModel {
                        name: __field0,
                        id: __field1,
                        created_date: __field2,
                        created_by: __field3,
                        updated_date: __field4,
                        updated_by: __field5,
                        is_delete: __field6,
                    })
                }
            }
            #[doc(hidden)]
            const FIELDS: &'static [&'static str] = &[
                "name",
                "id",
                "created_date",
                "created_by",
                "updated_date",
                "updated_by",
                "is_delete",
            ];
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                "TmpModel",
                FIELDS,
                __Visitor {
                    marker: _serde::__private::PhantomData::<TmpModel>,
                    lifetime: _serde::__private::PhantomData,
                },
            )
        }
    }
};
use sea_orm::PaginatorTrait;
use serde_json::Value;
#[automatically_derived]
/// Generated by light_macros
impl TmpModel {
    ///Get a model with a None Field
    pub fn new() -> Self {
        Self {
            name: None,
            id: None,
            created_date: None,
            created_by: None,
            updated_date: None,
            updated_by: None,
            is_delete: None,
        }
    }
    ///Get a model with a None Field
    pub fn init() -> Self {
        Self::new()
    }
    pub fn from_active_model(active_model: ActiveModel) -> Self {
        let mut em = Self::new();
        match active_model.name {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.name = Some(arg);
            }
            _ => {}
        }
        match active_model.id {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.id = Some(arg);
            }
            _ => {}
        }
        match active_model.created_date {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.created_date = Some(arg);
            }
            _ => {}
        }
        match active_model.created_by {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.created_by = Some(arg);
            }
            _ => {}
        }
        match active_model.updated_date {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.updated_date = Some(arg);
            }
            _ => {}
        }
        match active_model.updated_by {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.updated_by = Some(arg);
            }
            _ => {}
        }
        match active_model.is_delete {
            sea_orm::ActiveValue::Set(arg) | sea_orm::ActiveValue::Unchanged(arg) => {
                em.is_delete = Some(arg);
            }
            _ => {}
        }
        em
    }
    pub fn from_model(model: Model) -> Self {
        let mut em = Self::new();
        em.name = Some(model.name);
        em.id = Some(model.id);
        em.created_date = Some(model.created_date);
        em.created_by = Some(model.created_by);
        em.updated_date = Some(model.updated_date);
        em.updated_by = Some(model.updated_by);
        em.is_delete = Some(model.is_delete);
        em
    }
    ///
    pub fn new_insert_model(name: Option<String>) -> Self {
        let mut insert_model = TmpModel::new();
        insert_model.name = Some(name);
        insert_model
    }
    pub fn new_update_model(
        name: Option<String>,
        id: Uuid,
        created_date: DateTime,
        created_by: String,
        is_delete: i32,
    ) -> Self {
        let mut update_model = TmpModel::new();
        update_model.name = Some(name);
        update_model.id = Some(id);
        update_model.created_date = Some(created_date);
        update_model.created_by = Some(created_by);
        update_model.is_delete = Some(is_delete);
        update_model
    }
    pub fn into_active_model(self) -> ActiveModel {
        let mut active_model = ActiveModel {
            name: sea_orm::ActiveValue::NotSet,
            id: sea_orm::ActiveValue::NotSet,
            created_date: sea_orm::ActiveValue::NotSet,
            created_by: sea_orm::ActiveValue::NotSet,
            updated_date: sea_orm::ActiveValue::NotSet,
            updated_by: sea_orm::ActiveValue::NotSet,
            is_delete: sea_orm::ActiveValue::NotSet,
        };
        if let Some(vv) = self.name {
            active_model.name = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.id {
            active_model.id = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.created_date {
            active_model.created_date = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.created_by {
            active_model.created_by = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.updated_date {
            active_model.updated_date = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.updated_by {
            active_model.updated_by = sea_orm::ActiveValue::Set(vv.clone());
        }
        if let Some(vv) = self.is_delete {
            active_model.is_delete = sea_orm::ActiveValue::Set(vv.clone());
        }
        active_model
    }
    pub async fn save<C>(self, db: &C) -> Result<ActiveModel, DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        self.into_active_model().save(db).await
    }
    pub async fn insert<C>(self, db: &C) -> Result<Model, DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        self.into_active_model().insert(db).await
    }
    /**
      根据TMP的字段值构建查询条件
      None ==> is Null
      String ==> Like
      other ==> eq*/
    pub fn build_find_sts(self) -> (Select<Entity>) {
        let mut select = Entity::find();
        if let Some(vv) = self.id {
            select = select.filter(Column::Id.eq(vv));
        }
        if let Some(vv) = self.created_date {
            select = select.filter(Column::CreatedDate.eq(vv));
        }
        if let Some(vv) = self.updated_date {
            select = select.filter(Column::UpdatedDate.eq(vv));
        }
        if let Some(vv) = self.is_delete {
            select = select.filter(Column::IsDelete.eq(vv));
        }
        if let Some(vv) = self.created_by {
            select = select.filter(Column::CreatedBy.contains(vv));
        }
        if let Some(vv) = self.updated_by {
            select = select.filter(Column::UpdatedBy.contains(vv));
        }
        if let Some(vv) = self.name {
            match vv {
                Some(vvv) => {
                    select = select.filter(Column::Name.contains(vvv));
                }
                None => {
                    select = select.filter(Column::Name.is_null());
                }
            }
        }
        select
    }
    /**
      根据TMP的字段值构建查询条件
      None ==> is Null
      String ==> Like
      other ==> eq*/
    pub fn build_delete_sts(self) -> (sea_orm::DeleteMany<Entity>) {
        let mut sts = sea_orm::Delete::many(Entity);
        if let Some(vv) = self.id {
            sts = sts.filter(Column::Id.eq(vv));
        }
        if let Some(vv) = self.created_date {
            sts = sts.filter(Column::CreatedDate.eq(vv));
        }
        if let Some(vv) = self.updated_date {
            sts = sts.filter(Column::UpdatedDate.eq(vv));
        }
        if let Some(vv) = self.is_delete {
            sts = sts.filter(Column::IsDelete.eq(vv));
        }
        if let Some(vv) = self.created_by {
            sts = sts.filter(Column::CreatedBy.contains(vv));
        }
        if let Some(vv) = self.updated_by {
            sts = sts.filter(Column::UpdatedBy.contains(vv));
        }
        if let Some(vv) = self.name {
            match vv {
                Some(vvv) => {
                    sts = sts.filter(Column::Name.contains(vvv));
                }
                None => {
                    sts = sts.filter(Column::Name.is_null());
                }
            }
        }
        sts
    }
    /// 分页查询
    pub async fn page<C>(
        self,
        db: &C,
        current_page: u64,
        page_count: u64,
    ) -> Result<(Vec<Value>, u64, u64), DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        let select = Self::build_find_sts(self);
        let paginator = select.into_json().paginate(db, page_count);
        let pages_and_item = paginator.num_items_and_pages().await?;
        let page_data = paginator.fetch_page(current_page - 1).await?;
        Ok((page_data, pages_and_item.number_of_pages, pages_and_item.number_of_items))
    }
    pub async fn query<C>(self, db: &C) -> Result<Vec<Model>, DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        Self::build_find_sts(self).all(db).await
    }
    pub async fn query_all<C>(self, db: &C) -> Result<Vec<Model>, DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        Entity::find().all(db).await
    }
    pub async fn delete<C>(self, db: &C) -> Result<sea_orm::DeleteResult, DbErr>
    where
        C: sea_orm::entity::prelude::ConnectionTrait,
    {
        if let Some(id) = self.id {
            return light_common::axum_util::CommonResponse::from_result(
                Entity::delete_by_id(id).exec(db).await,
            );
        }
        TmpModel::build_delete_sts(self).exec(db).await
    }
}
#[automatically_derived]
impl std::default::Default for TmpModel {
    fn default() -> Self {
        TmpModel::new()
    }
}
#[automatically_derived]
impl sea_orm::entity::prelude::ActiveModelBehavior for ActiveModel {
    fn new() -> Self {
        <Self as ActiveModelTrait>::default()
    }
    #[allow(
        elided_named_lifetimes,
        clippy::async_yields_async,
        clippy::diverging_sub_expression,
        clippy::let_unit_value,
        clippy::needless_arbitrary_self_type,
        clippy::no_effect_underscore_binding,
        clippy::shadow_same,
        clippy::type_complexity,
        clippy::type_repetition_in_bounds,
        clippy::used_underscore_binding
    )]
    fn before_save<'life0, 'async_trait, C>(
        self,
        db: &'life0 C,
        insert: bool,
    ) -> ::core::pin::Pin<
        Box<
            dyn ::core::future::Future<
                Output = Result<Self, DbErr>,
            > + ::core::marker::Send + 'async_trait,
        >,
    >
    where
        C: ConnectionTrait,
        C: 'async_trait,
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            if let ::core::option::Option::Some(__ret) = ::core::option::Option::None::<
                Result<Self, DbErr>,
            > {
                #[allow(unreachable_code)] return __ret;
            }
            let mut __self = self;
            let insert = insert;
            let __ret: Result<Self, DbErr> = {
                if let sea_orm::ActiveValue::NotSet = __self.updated_date {
                    __self.updated_date = sea_orm::ActiveValue::Set(
                        chrono::Local::now().naive_local(),
                    );
                }
                if let sea_orm::ActiveValue::NotSet = __self.updated_by {
                    __self.updated_by = sea_orm::ActiveValue::Set(
                        light_common::constants::HOSTNAME.clone(),
                    );
                }
                if insert {
                    if let sea_orm::ActiveValue::NotSet = __self.created_date {
                        __self.created_date = sea_orm::ActiveValue::Set(
                            chrono::Local::now().naive_local(),
                        );
                    }
                    if let sea_orm::ActiveValue::NotSet = __self.created_by {
                        __self.created_by = sea_orm::ActiveValue::Set(
                            light_common::constants::HOSTNAME.clone(),
                        );
                    }
                    if let sea_orm::ActiveValue::NotSet = __self.id {
                        __self.id = sea_orm::ActiveValue::Set(Uuid::new_v4());
                    }
                    if let sea_orm::ActiveValue::NotSet = __self.is_delete {
                        __self.is_delete = sea_orm::ActiveValue::Set(0);
                    }
                }
                {
                    ::std::io::_print(
                        format_args!("!!!before_save, ActiveModelTrait: {0:?}\n", __self),
                    );
                };
                Ok(__self)
            };
            #[allow(unreachable_code)] __ret
        })
    }
    #[allow(
        elided_named_lifetimes,
        clippy::async_yields_async,
        clippy::diverging_sub_expression,
        clippy::let_unit_value,
        clippy::needless_arbitrary_self_type,
        clippy::no_effect_underscore_binding,
        clippy::shadow_same,
        clippy::type_complexity,
        clippy::type_repetition_in_bounds,
        clippy::used_underscore_binding
    )]
    fn after_save<'life0, 'async_trait, C>(
        model: <Self::Entity as EntityTrait>::Model,
        db: &'life0 C,
        insert: bool,
    ) -> ::core::pin::Pin<
        Box<
            dyn ::core::future::Future<
                Output = Result<<Self::Entity as EntityTrait>::Model, DbErr>,
            > + ::core::marker::Send + 'async_trait,
        >,
    >
    where
        C: ConnectionTrait,
        C: 'async_trait,
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            if let ::core::option::Option::Some(__ret) = ::core::option::Option::None::<
                Result<<Self::Entity as EntityTrait>::Model, DbErr>,
            > {
                #[allow(unreachable_code)] return __ret;
            }
            let model = model;
            let insert = insert;
            let __ret: Result<<Self::Entity as EntityTrait>::Model, DbErr> = {
                {
                    ::std::io::_print(
                        format_args!("###after_save, model: {0:?}\n", model),
                    );
                };
                Ok(model)
            };
            #[allow(unreachable_code)] __ret
        })
    }
    #[allow(
        elided_named_lifetimes,
        clippy::async_yields_async,
        clippy::diverging_sub_expression,
        clippy::let_unit_value,
        clippy::needless_arbitrary_self_type,
        clippy::no_effect_underscore_binding,
        clippy::shadow_same,
        clippy::type_complexity,
        clippy::type_repetition_in_bounds,
        clippy::used_underscore_binding
    )]
    fn before_delete<'life0, 'async_trait, C>(
        self,
        _db: &'life0 C,
    ) -> ::core::pin::Pin<
        Box<
            dyn ::core::future::Future<
                Output = Result<Self, DbErr>,
            > + ::core::marker::Send + 'async_trait,
        >,
    >
    where
        C: ConnectionTrait,
        C: 'async_trait,
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            if let ::core::option::Option::Some(__ret) = ::core::option::Option::None::<
                Result<Self, DbErr>,
            > {
                #[allow(unreachable_code)] return __ret;
            }
            let __self = self;
            let __ret: Result<Self, DbErr> = {
                {
                    ::std::io::_print(
                        format_args!("###before_delete, model: {0:?}\n", __self),
                    );
                };
                Ok(__self)
            };
            #[allow(unreachable_code)] __ret
        })
    }
    #[allow(
        elided_named_lifetimes,
        clippy::async_yields_async,
        clippy::diverging_sub_expression,
        clippy::let_unit_value,
        clippy::needless_arbitrary_self_type,
        clippy::no_effect_underscore_binding,
        clippy::shadow_same,
        clippy::type_complexity,
        clippy::type_repetition_in_bounds,
        clippy::used_underscore_binding
    )]
    fn after_delete<'life0, 'async_trait, C>(
        self,
        db: &'life0 C,
    ) -> ::core::pin::Pin<
        Box<
            dyn ::core::future::Future<
                Output = Result<Self, DbErr>,
            > + ::core::marker::Send + 'async_trait,
        >,
    >
    where
        C: ConnectionTrait,
        C: 'async_trait,
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            if let ::core::option::Option::Some(__ret) = ::core::option::Option::None::<
                Result<Self, DbErr>,
            > {
                #[allow(unreachable_code)] return __ret;
            }
            let __self = self;
            let __ret: Result<Self, DbErr> = {
                {
                    ::std::io::_print(
                        format_args!("###after_delete, model: {0:?}\n", __self),
                    );
                };
                Ok(__self)
            };
            #[allow(unreachable_code)] __ret
        })
    }
}
use sea_orm::IntoActiveModel;
impl axum::response::IntoResponse for Model {
    fn into_response(self) -> axum::response::Response {
        serde_json::to_string(&self).unwrap().into_response()
    }
}
pub fn add_route(
    r: axum::Router<sea_orm::DatabaseConnection>,
    path: &str,
) -> axum::Router<sea_orm::DatabaseConnection> {
    if path.is_empty() {
        {
            ::core::panicking::panic_fmt(format_args!("path is empty"));
        }
    }
    r.route(path, axum::routing::post(create_by_form))
}
pub async fn create_by_form(
    state: axum::extract::State<sea_orm::DatabaseConnection>,
    form: axum::extract::Form<TmpModel>,
) -> Result<Model, (axum::http::StatusCode, String)> {
    let db: &DatabaseConnection = &state;
    let rlt = form.0.into_active_model().insert(db).await;
    match rlt {
        Ok(rlt) => Ok(rlt),
        Err(e) => {
            {
                use ::tracing::__macro_support::Callsite as _;
                static __CALLSITE: ::tracing::callsite::DefaultCallsite = {
                    static META: ::tracing::Metadata<'static> = {
                        ::tracing_core::metadata::Metadata::new(
                            "event src-tauri\\light_macro\\tests\\test_expand_model.rs:41",
                            "test_expand_model",
                            ::tracing::Level::ERROR,
                            ::tracing_core::__macro_support::Option::Some(
                                "src-tauri\\light_macro\\tests\\test_expand_model.rs",
                            ),
                            ::tracing_core::__macro_support::Option::Some(41u32),
                            ::tracing_core::__macro_support::Option::Some(
                                "test_expand_model",
                            ),
                            ::tracing_core::field::FieldSet::new(
                                &["message"],
                                ::tracing_core::callsite::Identifier(&__CALLSITE),
                            ),
                            ::tracing::metadata::Kind::EVENT,
                        )
                    };
                    ::tracing::callsite::DefaultCallsite::new(&META)
                };
                let enabled = ::tracing::Level::ERROR
                    <= ::tracing::level_filters::STATIC_MAX_LEVEL
                    && ::tracing::Level::ERROR
                        <= ::tracing::level_filters::LevelFilter::current()
                    && {
                        let interest = __CALLSITE.interest();
                        !interest.is_never()
                            && ::tracing::__macro_support::__is_enabled(
                                __CALLSITE.metadata(),
                                interest,
                            )
                    };
                if enabled {
                    (|value_set: ::tracing::field::ValueSet| {
                        let meta = __CALLSITE.metadata();
                        ::tracing::Event::dispatch(meta, &value_set);
                        if match ::tracing::Level::ERROR {
                            ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                            ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                            ::tracing::Level::INFO => ::tracing::log::Level::Info,
                            ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                            _ => ::tracing::log::Level::Trace,
                        } <= ::tracing::log::STATIC_MAX_LEVEL
                        {
                            if !::tracing::dispatcher::has_been_set() {
                                {
                                    use ::tracing::log;
                                    let level = match ::tracing::Level::ERROR {
                                        ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                        ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                        ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                        ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                        _ => ::tracing::log::Level::Trace,
                                    };
                                    if level <= log::max_level() {
                                        let meta = __CALLSITE.metadata();
                                        let log_meta = log::Metadata::builder()
                                            .level(level)
                                            .target(meta.target())
                                            .build();
                                        let logger = log::logger();
                                        if logger.enabled(&log_meta) {
                                            ::tracing::__macro_support::__tracing_log(
                                                meta,
                                                logger,
                                                log_meta,
                                                &value_set,
                                            )
                                        }
                                    }
                                }
                            } else {
                                {}
                            }
                        } else {
                            {}
                        };
                    })({
                        #[allow(unused_imports)]
                        use ::tracing::field::{debug, display, Value};
                        let mut iter = __CALLSITE.metadata().fields().iter();
                        __CALLSITE
                            .metadata()
                            .fields()
                            .value_set(
                                &[
                                    (
                                        &::tracing::__macro_support::Iterator::next(&mut iter)
                                            .expect("FieldSet corrupted (this is a bug)"),
                                        ::tracing::__macro_support::Option::Some(
                                            &format_args!("create_by_form err; err:{0:?}", e)
                                                as &dyn Value,
                                        ),
                                    ),
                                ],
                            )
                    });
                } else {
                    if match ::tracing::Level::ERROR {
                        ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                        ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                        ::tracing::Level::INFO => ::tracing::log::Level::Info,
                        ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                        _ => ::tracing::log::Level::Trace,
                    } <= ::tracing::log::STATIC_MAX_LEVEL
                    {
                        if !::tracing::dispatcher::has_been_set() {
                            {
                                use ::tracing::log;
                                let level = match ::tracing::Level::ERROR {
                                    ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                    ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                    ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                    ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                    _ => ::tracing::log::Level::Trace,
                                };
                                if level <= log::max_level() {
                                    let meta = __CALLSITE.metadata();
                                    let log_meta = log::Metadata::builder()
                                        .level(level)
                                        .target(meta.target())
                                        .build();
                                    let logger = log::logger();
                                    if logger.enabled(&log_meta) {
                                        ::tracing::__macro_support::__tracing_log(
                                            meta,
                                            logger,
                                            log_meta,
                                            &{
                                                #[allow(unused_imports)]
                                                use ::tracing::field::{debug, display, Value};
                                                let mut iter = __CALLSITE.metadata().fields().iter();
                                                __CALLSITE
                                                    .metadata()
                                                    .fields()
                                                    .value_set(
                                                        &[
                                                            (
                                                                &::tracing::__macro_support::Iterator::next(&mut iter)
                                                                    .expect("FieldSet corrupted (this is a bug)"),
                                                                ::tracing::__macro_support::Option::Some(
                                                                    &format_args!("create_by_form err; err:{0:?}", e)
                                                                        as &dyn Value,
                                                                ),
                                                            ),
                                                        ],
                                                    )
                                            },
                                        )
                                    }
                                }
                            }
                        } else {
                            {}
                        }
                    } else {
                        {}
                    };
                }
            };
            Err((axum::http::StatusCode::FORBIDDEN, "创建失败:".into()))
        }
    }
}
#[automatically_derived]
impl ::core::cmp::Eq for Model {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {
        let _: ::core::cmp::AssertParamIsEq<Option<String>>;
        let _: ::core::cmp::AssertParamIsEq<Uuid>;
        let _: ::core::cmp::AssertParamIsEq<DateTime>;
        let _: ::core::cmp::AssertParamIsEq<String>;
        let _: ::core::cmp::AssertParamIsEq<i32>;
    }
}
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl _serde::Serialize for Model {
        fn serialize<__S>(
            &self,
            __serializer: __S,
        ) -> _serde::__private::Result<__S::Ok, __S::Error>
        where
            __S: _serde::Serializer,
        {
            let mut __serde_state = _serde::Serializer::serialize_struct(
                __serializer,
                "Model",
                false as usize + 1 + 1 + 1 + 1 + 1 + 1 + 1,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "name",
                &self.name,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "id",
                &self.id,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "created_date",
                &self.created_date,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "created_by",
                &self.created_by,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "updated_date",
                &self.updated_date,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "updated_by",
                &self.updated_by,
            )?;
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state,
                "is_delete",
                &self.is_delete,
            )?;
            _serde::ser::SerializeStruct::end(__serde_state)
        }
    }
};
#[doc(hidden)]
#[allow(
    non_upper_case_globals,
    unused_attributes,
    unused_qualifications,
    clippy::absolute_paths,
)]
const _: () = {
    #[allow(unused_extern_crates, clippy::useless_attribute)]
    extern crate serde as _serde;
    #[automatically_derived]
    impl<'de> _serde::Deserialize<'de> for Model {
        fn deserialize<__D>(
            __deserializer: __D,
        ) -> _serde::__private::Result<Self, __D::Error>
        where
            __D: _serde::Deserializer<'de>,
        {
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            enum __Field {
                __field0,
                __field1,
                __field2,
                __field3,
                __field4,
                __field5,
                __field6,
                __ignore,
            }
            #[doc(hidden)]
            struct __FieldVisitor;
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
                type Value = __Field;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private::Formatter,
                ) -> _serde::__private::fmt::Result {
                    _serde::__private::Formatter::write_str(
                        __formatter,
                        "field identifier",
                    )
                }
                fn visit_u64<__E>(
                    self,
                    __value: u64,
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        0u64 => _serde::__private::Ok(__Field::__field0),
                        1u64 => _serde::__private::Ok(__Field::__field1),
                        2u64 => _serde::__private::Ok(__Field::__field2),
                        3u64 => _serde::__private::Ok(__Field::__field3),
                        4u64 => _serde::__private::Ok(__Field::__field4),
                        5u64 => _serde::__private::Ok(__Field::__field5),
                        6u64 => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
                fn visit_str<__E>(
                    self,
                    __value: &str,
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        "name" => _serde::__private::Ok(__Field::__field0),
                        "id" => _serde::__private::Ok(__Field::__field1),
                        "created_date" => _serde::__private::Ok(__Field::__field2),
                        "created_by" => _serde::__private::Ok(__Field::__field3),
                        "updated_date" => _serde::__private::Ok(__Field::__field4),
                        "updated_by" => _serde::__private::Ok(__Field::__field5),
                        "is_delete" => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
                fn visit_bytes<__E>(
                    self,
                    __value: &[u8],
                ) -> _serde::__private::Result<Self::Value, __E>
                where
                    __E: _serde::de::Error,
                {
                    match __value {
                        b"name" => _serde::__private::Ok(__Field::__field0),
                        b"id" => _serde::__private::Ok(__Field::__field1),
                        b"created_date" => _serde::__private::Ok(__Field::__field2),
                        b"created_by" => _serde::__private::Ok(__Field::__field3),
                        b"updated_date" => _serde::__private::Ok(__Field::__field4),
                        b"updated_by" => _serde::__private::Ok(__Field::__field5),
                        b"is_delete" => _serde::__private::Ok(__Field::__field6),
                        _ => _serde::__private::Ok(__Field::__ignore),
                    }
                }
            }
            #[automatically_derived]
            impl<'de> _serde::Deserialize<'de> for __Field {
                #[inline]
                fn deserialize<__D>(
                    __deserializer: __D,
                ) -> _serde::__private::Result<Self, __D::Error>
                where
                    __D: _serde::Deserializer<'de>,
                {
                    _serde::Deserializer::deserialize_identifier(
                        __deserializer,
                        __FieldVisitor,
                    )
                }
            }
            #[doc(hidden)]
            struct __Visitor<'de> {
                marker: _serde::__private::PhantomData<Model>,
                lifetime: _serde::__private::PhantomData<&'de ()>,
            }
            #[automatically_derived]
            impl<'de> _serde::de::Visitor<'de> for __Visitor<'de> {
                type Value = Model;
                fn expecting(
                    &self,
                    __formatter: &mut _serde::__private::Formatter,
                ) -> _serde::__private::fmt::Result {
                    _serde::__private::Formatter::write_str(__formatter, "struct Model")
                }
                #[inline]
                fn visit_seq<__A>(
                    self,
                    mut __seq: __A,
                ) -> _serde::__private::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::SeqAccess<'de>,
                {
                    let __field0 = match _serde::de::SeqAccess::next_element::<
                        Option<String>,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    0usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field1 = match _serde::de::SeqAccess::next_element::<
                        Uuid,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    1usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field2 = match _serde::de::SeqAccess::next_element::<
                        DateTime,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    2usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field3 = match _serde::de::SeqAccess::next_element::<
                        String,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    3usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field4 = match _serde::de::SeqAccess::next_element::<
                        DateTime,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    4usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field5 = match _serde::de::SeqAccess::next_element::<
                        String,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    5usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    let __field6 = match _serde::de::SeqAccess::next_element::<
                        i32,
                    >(&mut __seq)? {
                        _serde::__private::Some(__value) => __value,
                        _serde::__private::None => {
                            return _serde::__private::Err(
                                _serde::de::Error::invalid_length(
                                    6usize,
                                    &"struct Model with 7 elements",
                                ),
                            );
                        }
                    };
                    _serde::__private::Ok(Model {
                        name: __field0,
                        id: __field1,
                        created_date: __field2,
                        created_by: __field3,
                        updated_date: __field4,
                        updated_by: __field5,
                        is_delete: __field6,
                    })
                }
                #[inline]
                fn visit_map<__A>(
                    self,
                    mut __map: __A,
                ) -> _serde::__private::Result<Self::Value, __A::Error>
                where
                    __A: _serde::de::MapAccess<'de>,
                {
                    let mut __field0: _serde::__private::Option<Option<String>> = _serde::__private::None;
                    let mut __field1: _serde::__private::Option<Uuid> = _serde::__private::None;
                    let mut __field2: _serde::__private::Option<DateTime> = _serde::__private::None;
                    let mut __field3: _serde::__private::Option<String> = _serde::__private::None;
                    let mut __field4: _serde::__private::Option<DateTime> = _serde::__private::None;
                    let mut __field5: _serde::__private::Option<String> = _serde::__private::None;
                    let mut __field6: _serde::__private::Option<i32> = _serde::__private::None;
                    while let _serde::__private::Some(__key) = _serde::de::MapAccess::next_key::<
                        __Field,
                    >(&mut __map)? {
                        match __key {
                            __Field::__field0 => {
                                if _serde::__private::Option::is_some(&__field0) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("name"),
                                    );
                                }
                                __field0 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<
                                        Option<String>,
                                    >(&mut __map)?,
                                );
                            }
                            __Field::__field1 => {
                                if _serde::__private::Option::is_some(&__field1) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field("id"),
                                    );
                                }
                                __field1 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<Uuid>(&mut __map)?,
                                );
                            }
                            __Field::__field2 => {
                                if _serde::__private::Option::is_some(&__field2) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "created_date",
                                        ),
                                    );
                                }
                                __field2 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<DateTime>(&mut __map)?,
                                );
                            }
                            __Field::__field3 => {
                                if _serde::__private::Option::is_some(&__field3) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "created_by",
                                        ),
                                    );
                                }
                                __field3 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<String>(&mut __map)?,
                                );
                            }
                            __Field::__field4 => {
                                if _serde::__private::Option::is_some(&__field4) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "updated_date",
                                        ),
                                    );
                                }
                                __field4 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<DateTime>(&mut __map)?,
                                );
                            }
                            __Field::__field5 => {
                                if _serde::__private::Option::is_some(&__field5) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "updated_by",
                                        ),
                                    );
                                }
                                __field5 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<String>(&mut __map)?,
                                );
                            }
                            __Field::__field6 => {
                                if _serde::__private::Option::is_some(&__field6) {
                                    return _serde::__private::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            "is_delete",
                                        ),
                                    );
                                }
                                __field6 = _serde::__private::Some(
                                    _serde::de::MapAccess::next_value::<i32>(&mut __map)?,
                                );
                            }
                            _ => {
                                let _ = _serde::de::MapAccess::next_value::<
                                    _serde::de::IgnoredAny,
                                >(&mut __map)?;
                            }
                        }
                    }
                    let __field0 = match __field0 {
                        _serde::__private::Some(__field0) => __field0,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("name")?
                        }
                    };
                    let __field1 = match __field1 {
                        _serde::__private::Some(__field1) => __field1,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("id")?
                        }
                    };
                    let __field2 = match __field2 {
                        _serde::__private::Some(__field2) => __field2,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("created_date")?
                        }
                    };
                    let __field3 = match __field3 {
                        _serde::__private::Some(__field3) => __field3,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("created_by")?
                        }
                    };
                    let __field4 = match __field4 {
                        _serde::__private::Some(__field4) => __field4,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("updated_date")?
                        }
                    };
                    let __field5 = match __field5 {
                        _serde::__private::Some(__field5) => __field5,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("updated_by")?
                        }
                    };
                    let __field6 = match __field6 {
                        _serde::__private::Some(__field6) => __field6,
                        _serde::__private::None => {
                            _serde::__private::de::missing_field("is_delete")?
                        }
                    };
                    _serde::__private::Ok(Model {
                        name: __field0,
                        id: __field1,
                        created_date: __field2,
                        created_by: __field3,
                        updated_date: __field4,
                        updated_by: __field5,
                        is_delete: __field6,
                    })
                }
            }
            #[doc(hidden)]
            const FIELDS: &'static [&'static str] = &[
                "name",
                "id",
                "created_date",
                "created_by",
                "updated_date",
                "updated_by",
                "is_delete",
            ];
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                "Model",
                FIELDS,
                __Visitor {
                    marker: _serde::__private::PhantomData::<Model>,
                    lifetime: _serde::__private::PhantomData,
                },
            )
        }
    }
};
pub enum Column {
    Name,
    Id,
    CreatedDate,
    CreatedBy,
    UpdatedDate,
    UpdatedBy,
    IsDelete,
}
#[automatically_derived]
impl ::core::marker::Copy for Column {}
#[automatically_derived]
impl ::core::clone::Clone for Column {
    #[inline]
    fn clone(&self) -> Column {
        *self
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for Column {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(
            f,
            match self {
                Column::Name => "Name",
                Column::Id => "Id",
                Column::CreatedDate => "CreatedDate",
                Column::CreatedBy => "CreatedBy",
                Column::UpdatedDate => "UpdatedDate",
                Column::UpdatedBy => "UpdatedBy",
                Column::IsDelete => "IsDelete",
            },
        )
    }
}
///An iterator over the variants of [Column]
#[allow(missing_copy_implementations)]
pub struct ColumnIter {
    idx: usize,
    back_idx: usize,
    marker: ::core::marker::PhantomData<()>,
}
impl ::core::fmt::Debug for ColumnIter {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("ColumnIter").field("len", &self.len()).finish()
    }
}
impl ColumnIter {
    fn get(&self, idx: usize) -> ::core::option::Option<Column> {
        match idx {
            0usize => ::core::option::Option::Some(Column::Name),
            1usize => ::core::option::Option::Some(Column::Id),
            2usize => ::core::option::Option::Some(Column::CreatedDate),
            3usize => ::core::option::Option::Some(Column::CreatedBy),
            4usize => ::core::option::Option::Some(Column::UpdatedDate),
            5usize => ::core::option::Option::Some(Column::UpdatedBy),
            6usize => ::core::option::Option::Some(Column::IsDelete),
            _ => ::core::option::Option::None,
        }
    }
}
impl sea_orm::strum::IntoEnumIterator for Column {
    type Iterator = ColumnIter;
    fn iter() -> ColumnIter {
        ColumnIter {
            idx: 0,
            back_idx: 0,
            marker: ::core::marker::PhantomData,
        }
    }
}
impl Iterator for ColumnIter {
    type Item = Column;
    fn next(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        self.nth(0)
    }
    fn size_hint(&self) -> (usize, ::core::option::Option<usize>) {
        let t = if self.idx + self.back_idx >= 7usize {
            0
        } else {
            7usize - self.idx - self.back_idx
        };
        (t, Some(t))
    }
    fn nth(&mut self, n: usize) -> ::core::option::Option<<Self as Iterator>::Item> {
        let idx = self.idx + n + 1;
        if idx + self.back_idx > 7usize {
            self.idx = 7usize;
            ::core::option::Option::None
        } else {
            self.idx = idx;
            ColumnIter::get(self, idx - 1)
        }
    }
}
impl ExactSizeIterator for ColumnIter {
    fn len(&self) -> usize {
        self.size_hint().0
    }
}
impl DoubleEndedIterator for ColumnIter {
    fn next_back(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        let back_idx = self.back_idx + 1;
        if self.idx + back_idx > 7usize {
            self.back_idx = 7usize;
            ::core::option::Option::None
        } else {
            self.back_idx = back_idx;
            ColumnIter::get(self, 7usize - self.back_idx)
        }
    }
}
impl ::core::iter::FusedIterator for ColumnIter {}
impl Clone for ColumnIter {
    fn clone(&self) -> ColumnIter {
        ColumnIter {
            idx: self.idx,
            back_idx: self.back_idx,
            marker: self.marker.clone(),
        }
    }
}
#[automatically_derived]
impl Column {
    fn default_as_str(&self) -> &str {
        match self {
            Self::Name => "name",
            Self::Id => "id",
            Self::CreatedDate => "created_date",
            Self::CreatedBy => "created_by",
            Self::UpdatedDate => "updated_date",
            Self::UpdatedBy => "updated_by",
            Self::IsDelete => "is_delete",
        }
    }
}
#[automatically_derived]
impl std::str::FromStr for Column {
    type Err = sea_orm::ColumnFromStrErr;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "name" | "name" | "name" => Ok(Column::Name),
            "id" | "id" | "id" => Ok(Column::Id),
            "created_date" | "createdDate" | "created_date" => Ok(Column::CreatedDate),
            "created_by" | "createdBy" | "created_by" => Ok(Column::CreatedBy),
            "updated_date" | "updatedDate" | "updated_date" => Ok(Column::UpdatedDate),
            "updated_by" | "updatedBy" | "updated_by" => Ok(Column::UpdatedBy),
            "is_delete" | "isDelete" | "is_delete" => Ok(Column::IsDelete),
            _ => Err(sea_orm::ColumnFromStrErr(s.to_owned())),
        }
    }
}
#[automatically_derived]
impl sea_orm::Iden for Column {
    fn unquoted(&self, s: &mut dyn std::fmt::Write) {
        s.write_fmt(format_args!("{0}", sea_orm::IdenStatic::as_str(self))).unwrap();
    }
}
#[automatically_derived]
impl sea_orm::IdenStatic for Column {
    fn as_str(&self) -> &str {
        self.default_as_str()
    }
}
impl ColumnTrait for Column {
    type EntityName = Entity;
    fn def(&self) -> ColumnDef {
        match self {
            Self::Name => ColumnType::String(StringLen::None).def().null(),
            Self::Id => ColumnType::Uuid.def(),
            Self::CreatedDate => ColumnType::DateTime.def(),
            Self::CreatedBy => ColumnType::String(StringLen::None).def(),
            Self::UpdatedDate => ColumnType::DateTime.def(),
            Self::UpdatedBy => ColumnType::String(StringLen::None).def(),
            Self::IsDelete => ColumnType::Integer.def(),
        }
    }
}
pub enum Relation {}
#[automatically_derived]
impl ::core::marker::Copy for Relation {}
#[automatically_derived]
impl ::core::clone::Clone for Relation {
    #[inline]
    fn clone(&self) -> Relation {
        *self
    }
}
#[automatically_derived]
impl ::core::fmt::Debug for Relation {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        match *self {}
    }
}
///An iterator over the variants of [Relation]
#[allow(missing_copy_implementations)]
pub struct RelationIter {
    idx: usize,
    back_idx: usize,
    marker: ::core::marker::PhantomData<()>,
}
impl ::core::fmt::Debug for RelationIter {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("RelationIter").field("len", &self.len()).finish()
    }
}
impl RelationIter {
    fn get(&self, idx: usize) -> ::core::option::Option<Relation> {
        match idx {
            _ => ::core::option::Option::None,
        }
    }
}
impl sea_orm::strum::IntoEnumIterator for Relation {
    type Iterator = RelationIter;
    fn iter() -> RelationIter {
        RelationIter {
            idx: 0,
            back_idx: 0,
            marker: ::core::marker::PhantomData,
        }
    }
}
impl Iterator for RelationIter {
    type Item = Relation;
    fn next(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        self.nth(0)
    }
    fn size_hint(&self) -> (usize, ::core::option::Option<usize>) {
        let t = if self.idx + self.back_idx >= 0usize {
            0
        } else {
            0usize - self.idx - self.back_idx
        };
        (t, Some(t))
    }
    fn nth(&mut self, n: usize) -> ::core::option::Option<<Self as Iterator>::Item> {
        let idx = self.idx + n + 1;
        if idx + self.back_idx > 0usize {
            self.idx = 0usize;
            ::core::option::Option::None
        } else {
            self.idx = idx;
            RelationIter::get(self, idx - 1)
        }
    }
}
impl ExactSizeIterator for RelationIter {
    fn len(&self) -> usize {
        self.size_hint().0
    }
}
impl DoubleEndedIterator for RelationIter {
    fn next_back(&mut self) -> ::core::option::Option<<Self as Iterator>::Item> {
        let back_idx = self.back_idx + 1;
        if self.idx + back_idx > 0usize {
            self.back_idx = 0usize;
            ::core::option::Option::None
        } else {
            self.back_idx = back_idx;
            RelationIter::get(self, 0usize - self.back_idx)
        }
    }
}
impl ::core::iter::FusedIterator for RelationIter {}
impl Clone for RelationIter {
    fn clone(&self) -> RelationIter {
        RelationIter {
            idx: self.idx,
            back_idx: self.back_idx,
            marker: self.marker.clone(),
        }
    }
}
impl RelationTrait for Relation {
    fn def(&self) -> RelationDef {
        {
            ::core::panicking::panic_fmt(format_args!("No RelationDef"));
        }
    }
}
pub struct TestStc {
    pub name: Option<String>,
}
impl TestStc {
    pub fn new() -> Self {
        Self { name: None }
    }
}
extern crate test;
#[rustc_test_marker = "test_expand_model_save"]
#[doc(hidden)]
pub const test_expand_model_save: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_save"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 100usize,
        start_col: 4usize,
        end_line: 100usize,
        end_col: 26usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_save()),
    ),
};
fn test_expand_model_save() {
    let (db, rt) = init_test();
    let tmp_model = TmpModel::new();
    rt.block_on(async {
        let active_model = tmp_model.save(&db).await.expect("save failed");
        if let ActiveModel {
            id: Unchanged(id),
            created_date: Unchanged(created_date),
            created_by: Unchanged(created_by),
            is_delete: Unchanged(is_delete),
            ..
        } = active_model {
            let new_name = "new_update_model---".to_string();
            let model = TmpModel::new_update_model(
                    Some(new_name.clone()),
                    id,
                    created_date,
                    created_by,
                    is_delete,
                )
                .save(&db)
                .await
                .expect("save failed");
            match (&model.name, &Unchanged(Some(new_name))) {
                (left_val, right_val) => {
                    if !(*left_val == *right_val) {
                        let kind = ::core::panicking::AssertKind::Eq;
                        ::core::panicking::assert_failed(
                            kind,
                            &*left_val,
                            &*right_val,
                            ::core::option::Option::None,
                        );
                    }
                }
            };
        }
    })
}
extern crate test;
#[rustc_test_marker = "test_expand_model_del"]
#[doc(hidden)]
pub const test_expand_model_del: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_del"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 130usize,
        start_col: 4usize,
        end_line: 130usize,
        end_col: 25usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_del()),
    ),
};
fn test_expand_model_del() {
    let (db, rt) = init_test();
    let tmp_model = TmpModel::new();
    rt.block_on(async {
        let active_model = tmp_model.save(&db).await.expect("save failed");
        if let ActiveModel { id: Unchanged(id), .. } = active_model {
            let delete_rlt: DeleteResult = TmpModel {
                id: Some(id),
                ..TmpModel::default()
            }
                .delete(&db)
                .await
                .expect("delete failed");
            match (&delete_rlt.rows_affected, &1) {
                (left_val, right_val) => {
                    if !(*left_val == *right_val) {
                        let kind = ::core::panicking::AssertKind::Eq;
                        ::core::panicking::assert_failed(
                            kind,
                            &*left_val,
                            &*right_val,
                            ::core::option::Option::None,
                        );
                    }
                }
            };
        }
    });
}
extern crate test;
#[rustc_test_marker = "test_expand_model_build_query"]
#[doc(hidden)]
pub const test_expand_model_build_query: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_build_query"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 152usize,
        start_col: 4usize,
        end_line: 152usize,
        end_col: 33usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_build_query()),
    ),
};
fn test_expand_model_build_query() {
    let (db, rt) = init_test();
    let mut a_model = TmpModel::new_insert_model(Some("ame".into()));
    a_model.created_by = Some("HT-WIN1".into());
    let select = a_model.clone().build_find_sts();
    let result = rt.block_on(async { select.all(&db).await.unwrap() });
    {
        ::std::io::_print(format_args!("len:{0}, result:{1:?}\n", result.len(), result));
    };
    a_model.name = Some(None);
    let sql = a_model.build_find_sts().build(DatabaseBackend::Sqlite).to_string();
    {
        ::std::io::_print(format_args!("sql:{0}\n", sql));
    };
}
extern crate test;
#[rustc_test_marker = "test_expand_model_find"]
#[doc(hidden)]
pub const test_expand_model_find: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_find"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 169usize,
        start_col: 4usize,
        end_line: 169usize,
        end_col: 26usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_find()),
    ),
};
fn test_expand_model_find() {
    let (db, rt) = init_test();
    let a_model = TmpModel::new_insert_model(Some("name".into()));
    let res = rt
        .block_on(async {
            a_model.clone().into_active_model().insert(&db).await.expect("insert failed")
        });
    rt.block_on(async {
        let mut tmp_model = a_model.clone();
        tmp_model.id = Some(res.id);
        let result = tmp_model.clone().page(&db, 1, 10).await;
        if let Ok((rlt, totel_page, totel_count)) = result {
            {
                ::std::io::_print(
                    format_args!(
                        "totel_page:{0}, totel_count:{1}\n",
                        totel_page,
                        totel_count,
                    ),
                );
            };
            {
                ::std::io::_print(format_args!("{0:?}\n", rlt));
            };
        }
        let rr = a_model.clone().query_all(&db).await;
        if let Ok(rr1) = rr {
            {
                ::std::io::_print(format_args!("query_all: {0:?}\n", rr1));
            };
        }
        let rr = tmp_model.clone().query(&db).await;
        if let Ok(rr1) = rr {
            {
                ::std::io::_print(format_args!("query rr1: {0:?}\n", rr1));
            };
        }
        {
            ::std::io::_print(format_args!("\n"));
        }
    })
}
extern crate test;
#[rustc_test_marker = "test_expand_model_into_insert"]
#[doc(hidden)]
pub const test_expand_model_into_insert: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_into_insert"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 210usize,
        start_col: 4usize,
        end_line: 210usize,
        end_col: 33usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_into_insert()),
    ),
};
fn test_expand_model_into_insert() {
    let (db, rt) = init_test();
    TmpModel::new();
    let insert_model = TmpModel::new_insert_model(Some("name".into()));
    let a_model = insert_model.into_active_model();
    let res = rt
        .block_on(async { a_model.clone().insert(&db).await.expect("insert failed") });
    match (&res.is_delete, &0) {
        (left_val, right_val) => {
            if !(*left_val == *right_val) {
                let kind = ::core::panicking::AssertKind::Eq;
                ::core::panicking::assert_failed(
                    kind,
                    &*left_val,
                    &*right_val,
                    ::core::option::Option::None,
                );
            }
        }
    };
    match (&res.id.to_string().len(), &0) {
        (left_val, right_val) => {
            if *left_val == *right_val {
                let kind = ::core::panicking::AssertKind::Ne;
                ::core::panicking::assert_failed(
                    kind,
                    &*left_val,
                    &*right_val,
                    ::core::option::Option::None,
                );
            }
        }
    };
}
extern crate test;
#[rustc_test_marker = "test_expand_model_into_save"]
#[doc(hidden)]
pub const test_expand_model_into_save: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_into_save"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 222usize,
        start_col: 4usize,
        end_line: 222usize,
        end_col: 31usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_into_save()),
    ),
};
fn test_expand_model_into_save() {
    let (db, rt) = init_test();
    let model = rt
        .block_on(async {
            let tmp_model = TmpModel::new_insert_model(None);
            tmp_model.into_active_model().save(&db).await.expect("save failed")
        });
    match (&model.name, &Unchanged(None)) {
        (left_val, right_val) => {
            if !(*left_val == *right_val) {
                let kind = ::core::panicking::AssertKind::Eq;
                ::core::panicking::assert_failed(
                    kind,
                    &*left_val,
                    &*right_val,
                    ::core::option::Option::None,
                );
            }
        }
    };
    rt.block_on(async {
        if let ActiveModel {
            id: Unchanged(id),
            created_date: Unchanged(created_date),
            created_by: Unchanged(created_by),
            is_delete: Unchanged(is_delete),
            ..
        } = model {
            let model = TmpModel::new_update_model(
                    Some("new_update_model".into()),
                    id,
                    created_date,
                    created_by,
                    is_delete,
                )
                .into_active_model()
                .save(&db)
                .await
                .expect("save failed");
            return model;
        }
        {
            ::core::panicking::panic_fmt(format_args!("save failed"));
        }
    });
    {
        ::std::io::_print(format_args!("\n"));
    }
}
extern crate test;
#[rustc_test_marker = "test_expand_model_into_delete"]
#[doc(hidden)]
pub const test_expand_model_into_delete: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_expand_model_into_delete"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 264usize,
        start_col: 4usize,
        end_line: 264usize,
        end_col: 33usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(
        #[coverage(off)]
        || test::assert_test_result(test_expand_model_into_delete()),
    ),
};
fn test_expand_model_into_delete() {
    let (db, rt) = init_test();
    rt.block_on(async {
        let mut tmp_model = TmpModel::new_insert_model(None);
        let model = tmp_model
            .clone()
            .into_active_model()
            .save(&db)
            .await
            .expect("save failed");
        if let Unchanged(id) = model.id {
            tmp_model.id = Some(id);
            let delete_result = tmp_model.into_active_model().delete(&db).await;
            {
                ::std::io::_print(format_args!("delete_result: {0:?}\n", delete_result));
            }
        }
    });
}
fn init_test() -> (DatabaseConnection, &'static tokio::runtime::Runtime) {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_test_writer()
        .init();
    let db = light_common::conf::get_sqlite_conn().expect("connect db failed");
    let rt = &light_common::constants::RUN_TIEM;
    rt.block_on(async {
        db.execute(
                Statement::from_string(
                    DatabaseBackend::Sqlite,
                    r"
create table  IF NOT EXISTS macro_test(
    name         varchar,
    id           uuid_text     not null
        primary key,
    created_date datetime_text not null,
    created_by   varchar       ,
    updated_date datetime_text not null,
    updated_by   varchar       ,
    is_delete    integer       not null
);",
                ),
            )
            .await
            .expect("drop db failed")
    });
    (db, rt)
}
extern crate test;
#[rustc_test_marker = "test"]
#[doc(hidden)]
pub const test: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 312usize,
        start_col: 4usize,
        end_line: 312usize,
        end_col: 8usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(#[coverage(off)] || test::assert_test_result(test())),
};
fn test() {
    let insert_model = TmpModel::new_insert_model(Some("name".into()));
    let mut clone = insert_model.clone();
    clone.id = Some(Uuid::new_v4());
    {
        ::std::io::_print(format_args!("{0:?}\n", clone));
    };
    {
        ::std::io::_print(format_args!("{0:?}\n", insert_model));
    }
}
extern crate test;
#[rustc_test_marker = "test_axum"]
#[doc(hidden)]
pub const test_axum: test::TestDescAndFn = test::TestDescAndFn {
    desc: test::TestDesc {
        name: test::StaticTestName("test_axum"),
        ignore: false,
        ignore_message: ::core::option::Option::None,
        source_file: "src-tauri\\light_macro\\tests\\test_expand_model.rs",
        start_line: 321usize,
        start_col: 4usize,
        end_line: 321usize,
        end_col: 13usize,
        compile_fail: false,
        no_run: false,
        should_panic: test::ShouldPanic::No,
        test_type: test::TestType::IntegrationTest,
    },
    testfn: test::StaticTestFn(#[coverage(off)] || test::assert_test_result(test_axum())),
};
fn test_axum() {
    let (db, rt) = init_test();
    rt.block_on(async move {
        let app = Router::new();
        let app: Router<DatabaseConnection> = add_route(app, "/api/macro");
        let app = app.route("/hello", get(|| async { "Hello!" }));
        {
            use ::tracing::__macro_support::Callsite as _;
            static __CALLSITE: ::tracing::callsite::DefaultCallsite = {
                static META: ::tracing::Metadata<'static> = {
                    ::tracing_core::metadata::Metadata::new(
                        "event src-tauri\\light_macro\\tests\\test_expand_model.rs:328",
                        "test_expand_model",
                        ::tracing::Level::TRACE,
                        ::tracing_core::__macro_support::Option::Some(
                            "src-tauri\\light_macro\\tests\\test_expand_model.rs",
                        ),
                        ::tracing_core::__macro_support::Option::Some(328u32),
                        ::tracing_core::__macro_support::Option::Some(
                            "test_expand_model",
                        ),
                        ::tracing_core::field::FieldSet::new(
                            &["message"],
                            ::tracing_core::callsite::Identifier(&__CALLSITE),
                        ),
                        ::tracing::metadata::Kind::EVENT,
                    )
                };
                ::tracing::callsite::DefaultCallsite::new(&META)
            };
            let enabled = ::tracing::Level::TRACE
                <= ::tracing::level_filters::STATIC_MAX_LEVEL
                && ::tracing::Level::TRACE
                    <= ::tracing::level_filters::LevelFilter::current()
                && {
                    let interest = __CALLSITE.interest();
                    !interest.is_never()
                        && ::tracing::__macro_support::__is_enabled(
                            __CALLSITE.metadata(),
                            interest,
                        )
                };
            if enabled {
                (|value_set: ::tracing::field::ValueSet| {
                    let meta = __CALLSITE.metadata();
                    ::tracing::Event::dispatch(meta, &value_set);
                    if match ::tracing::Level::TRACE {
                        ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                        ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                        ::tracing::Level::INFO => ::tracing::log::Level::Info,
                        ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                        _ => ::tracing::log::Level::Trace,
                    } <= ::tracing::log::STATIC_MAX_LEVEL
                    {
                        if !::tracing::dispatcher::has_been_set() {
                            {
                                use ::tracing::log;
                                let level = match ::tracing::Level::TRACE {
                                    ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                    ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                    ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                    ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                    _ => ::tracing::log::Level::Trace,
                                };
                                if level <= log::max_level() {
                                    let meta = __CALLSITE.metadata();
                                    let log_meta = log::Metadata::builder()
                                        .level(level)
                                        .target(meta.target())
                                        .build();
                                    let logger = log::logger();
                                    if logger.enabled(&log_meta) {
                                        ::tracing::__macro_support::__tracing_log(
                                            meta,
                                            logger,
                                            log_meta,
                                            &value_set,
                                        )
                                    }
                                }
                            }
                        } else {
                            {}
                        }
                    } else {
                        {}
                    };
                })({
                    #[allow(unused_imports)]
                    use ::tracing::field::{debug, display, Value};
                    let mut iter = __CALLSITE.metadata().fields().iter();
                    __CALLSITE
                        .metadata()
                        .fields()
                        .value_set(
                            &[
                                (
                                    &::tracing::__macro_support::Iterator::next(&mut iter)
                                        .expect("FieldSet corrupted (this is a bug)"),
                                    ::tracing::__macro_support::Option::Some(
                                        &format_args!("route: {0:?}", app) as &dyn Value,
                                    ),
                                ),
                            ],
                        )
                });
            } else {
                if match ::tracing::Level::TRACE {
                    ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                    ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                    ::tracing::Level::INFO => ::tracing::log::Level::Info,
                    ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                    _ => ::tracing::log::Level::Trace,
                } <= ::tracing::log::STATIC_MAX_LEVEL
                {
                    if !::tracing::dispatcher::has_been_set() {
                        {
                            use ::tracing::log;
                            let level = match ::tracing::Level::TRACE {
                                ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                _ => ::tracing::log::Level::Trace,
                            };
                            if level <= log::max_level() {
                                let meta = __CALLSITE.metadata();
                                let log_meta = log::Metadata::builder()
                                    .level(level)
                                    .target(meta.target())
                                    .build();
                                let logger = log::logger();
                                if logger.enabled(&log_meta) {
                                    ::tracing::__macro_support::__tracing_log(
                                        meta,
                                        logger,
                                        log_meta,
                                        &{
                                            #[allow(unused_imports)]
                                            use ::tracing::field::{debug, display, Value};
                                            let mut iter = __CALLSITE.metadata().fields().iter();
                                            __CALLSITE
                                                .metadata()
                                                .fields()
                                                .value_set(
                                                    &[
                                                        (
                                                            &::tracing::__macro_support::Iterator::next(&mut iter)
                                                                .expect("FieldSet corrupted (this is a bug)"),
                                                            ::tracing::__macro_support::Option::Some(
                                                                &format_args!("route: {0:?}", app) as &dyn Value,
                                                            ),
                                                        ),
                                                    ],
                                                )
                                        },
                                    )
                                }
                            }
                        }
                    } else {
                        {}
                    }
                } else {
                    {}
                };
            }
        };
        let url = "0.0.0.0:8989";
        let listener = tokio::net::TcpListener::bind(url).await.unwrap();
        {
            use ::tracing::__macro_support::Callsite as _;
            static __CALLSITE: ::tracing::callsite::DefaultCallsite = {
                static META: ::tracing::Metadata<'static> = {
                    ::tracing_core::metadata::Metadata::new(
                        "event src-tauri\\light_macro\\tests\\test_expand_model.rs:331",
                        "test_expand_model",
                        ::tracing::Level::DEBUG,
                        ::tracing_core::__macro_support::Option::Some(
                            "src-tauri\\light_macro\\tests\\test_expand_model.rs",
                        ),
                        ::tracing_core::__macro_support::Option::Some(331u32),
                        ::tracing_core::__macro_support::Option::Some(
                            "test_expand_model",
                        ),
                        ::tracing_core::field::FieldSet::new(
                            &["message"],
                            ::tracing_core::callsite::Identifier(&__CALLSITE),
                        ),
                        ::tracing::metadata::Kind::EVENT,
                    )
                };
                ::tracing::callsite::DefaultCallsite::new(&META)
            };
            let enabled = ::tracing::Level::DEBUG
                <= ::tracing::level_filters::STATIC_MAX_LEVEL
                && ::tracing::Level::DEBUG
                    <= ::tracing::level_filters::LevelFilter::current()
                && {
                    let interest = __CALLSITE.interest();
                    !interest.is_never()
                        && ::tracing::__macro_support::__is_enabled(
                            __CALLSITE.metadata(),
                            interest,
                        )
                };
            if enabled {
                (|value_set: ::tracing::field::ValueSet| {
                    let meta = __CALLSITE.metadata();
                    ::tracing::Event::dispatch(meta, &value_set);
                    if match ::tracing::Level::DEBUG {
                        ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                        ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                        ::tracing::Level::INFO => ::tracing::log::Level::Info,
                        ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                        _ => ::tracing::log::Level::Trace,
                    } <= ::tracing::log::STATIC_MAX_LEVEL
                    {
                        if !::tracing::dispatcher::has_been_set() {
                            {
                                use ::tracing::log;
                                let level = match ::tracing::Level::DEBUG {
                                    ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                    ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                    ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                    ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                    _ => ::tracing::log::Level::Trace,
                                };
                                if level <= log::max_level() {
                                    let meta = __CALLSITE.metadata();
                                    let log_meta = log::Metadata::builder()
                                        .level(level)
                                        .target(meta.target())
                                        .build();
                                    let logger = log::logger();
                                    if logger.enabled(&log_meta) {
                                        ::tracing::__macro_support::__tracing_log(
                                            meta,
                                            logger,
                                            log_meta,
                                            &value_set,
                                        )
                                    }
                                }
                            }
                        } else {
                            {}
                        }
                    } else {
                        {}
                    };
                })({
                    #[allow(unused_imports)]
                    use ::tracing::field::{debug, display, Value};
                    let mut iter = __CALLSITE.metadata().fields().iter();
                    __CALLSITE
                        .metadata()
                        .fields()
                        .value_set(
                            &[
                                (
                                    &::tracing::__macro_support::Iterator::next(&mut iter)
                                        .expect("FieldSet corrupted (this is a bug)"),
                                    ::tracing::__macro_support::Option::Some(
                                        &format_args!("listen on {0}", url) as &dyn Value,
                                    ),
                                ),
                            ],
                        )
                });
            } else {
                if match ::tracing::Level::DEBUG {
                    ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                    ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                    ::tracing::Level::INFO => ::tracing::log::Level::Info,
                    ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                    _ => ::tracing::log::Level::Trace,
                } <= ::tracing::log::STATIC_MAX_LEVEL
                {
                    if !::tracing::dispatcher::has_been_set() {
                        {
                            use ::tracing::log;
                            let level = match ::tracing::Level::DEBUG {
                                ::tracing::Level::ERROR => ::tracing::log::Level::Error,
                                ::tracing::Level::WARN => ::tracing::log::Level::Warn,
                                ::tracing::Level::INFO => ::tracing::log::Level::Info,
                                ::tracing::Level::DEBUG => ::tracing::log::Level::Debug,
                                _ => ::tracing::log::Level::Trace,
                            };
                            if level <= log::max_level() {
                                let meta = __CALLSITE.metadata();
                                let log_meta = log::Metadata::builder()
                                    .level(level)
                                    .target(meta.target())
                                    .build();
                                let logger = log::logger();
                                if logger.enabled(&log_meta) {
                                    ::tracing::__macro_support::__tracing_log(
                                        meta,
                                        logger,
                                        log_meta,
                                        &{
                                            #[allow(unused_imports)]
                                            use ::tracing::field::{debug, display, Value};
                                            let mut iter = __CALLSITE.metadata().fields().iter();
                                            __CALLSITE
                                                .metadata()
                                                .fields()
                                                .value_set(
                                                    &[
                                                        (
                                                            &::tracing::__macro_support::Iterator::next(&mut iter)
                                                                .expect("FieldSet corrupted (this is a bug)"),
                                                            ::tracing::__macro_support::Option::Some(
                                                                &format_args!("listen on {0}", url) as &dyn Value,
                                                            ),
                                                        ),
                                                    ],
                                                )
                                        },
                                    )
                                }
                            }
                        }
                    } else {
                        {}
                    }
                } else {
                    {}
                };
            }
        };
        axum::serve(listener, app.with_state(db)).await.expect("err start web server");
    })
}
#[rustc_main]
#[coverage(off)]
#[doc(hidden)]
pub fn main() -> () {
    extern crate test;
    test::test_main_static(
        &[
            &test,
            &test_axum,
            &test_expand_model_build_query,
            &test_expand_model_del,
            &test_expand_model_find,
            &test_expand_model_into_delete,
            &test_expand_model_into_insert,
            &test_expand_model_into_save,
            &test_expand_model_save,
        ],
    )
}
