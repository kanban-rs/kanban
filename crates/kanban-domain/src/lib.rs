pub mod error;

pub mod archival;
pub mod archived_board;
pub mod archived_card;
pub mod board;
pub mod board_factory;
pub mod capabilities;
pub mod card;
pub mod card_factory;
pub mod card_lifecycle;
pub mod card_listing;
pub mod column;
pub mod column_factory;
pub mod command_batch;
pub mod command_store;
pub mod commands;
pub mod completion_derivation;
pub mod controller;
pub mod counter_derivation;
pub mod create_outcome;
pub mod data_store;
pub mod dependencies;
pub mod editable;
pub mod export;
pub mod field_update;
pub mod filter;
pub mod graph_operations;
pub mod invalidation;
pub mod label;
pub mod load_state;
pub mod model;
pub mod mutation_operations;
pub mod operations;
pub mod prefix;
pub mod prefix_backfill;
pub mod prefix_integrity;
pub mod prefix_resolution;
pub mod query;
pub mod resolved;
pub mod search;
pub mod snapshot;
pub mod sort;
pub mod sprint;
pub mod sprint_factory;
pub mod sprint_log;
pub mod sprint_membership;
pub mod task_list_view;
pub mod undo_operations;
pub mod wip;

pub use archival::{ArchiveMetadata, Archived, ArchivedEntity, NoContext};
pub use archived_board::{ArchivedBoard, ArchivedBoardSummary};
pub use archived_card::{ArchivedCard, CardRestoreContext};
pub use board::{
    get_active_sprint_card_prefix_override, get_active_sprint_prefix_override, Board, BoardId,
    BoardSortField, BoardUpdate, SortField, SortOrder, DEFAULT_ARCHIVED_BOARD_SORT,
    DEFAULT_BOARD_SORT_LIVE,
};
pub use board_factory::{BoardRecord, NewBoard};
pub use capabilities::{capability_violations, CAPABILITY_MANIFEST};
pub use card::{
    AnimationType, Card, CardId, CardPriority, CardStatus, CardSummary, CardUpdate,
    CreateCardOptions,
};
pub use card_factory::{CardRecord, NewCard};
pub use card_listing::{CardListing, CardListingKey, CardListingPage, CardListingPageData};
pub use column::{Column, ColumnId, ColumnUpdate, DEFAULT_TEMPLATE_COLUMNS};
pub use column_factory::{ColumnRecord, NewColumn};
pub use counter_derivation::{
    counters_implied_by, merge_counter_rows, namespaces_addressed_by, stamp_card_prefix,
};
pub use create_outcome::{
    BoardCreateOutcome, CardCreateOutcome, ColumnCreateOutcome, SprintCreateOutcome,
};
pub use dependencies::{
    BlocksEdge, CardEdgeType, DependencyGraph, RelatesEdge, RelatesKind, Severity, SpawnsEdge,
};
pub use editable::{BoardSettingsDto, CardMetadataDto};
pub use export::{AllBoardsExport, BoardExport, BoardExporter, BoardImporter, ImportedEntities};
pub use field_update::FieldUpdate;
pub use filter::CardFilters;
pub use graph_operations::GraphOperations;
pub use invalidation::{
    invalidation_from_batch, invalidation_from_inverse, EntityIds, Invalidation,
};
pub use label::Label;
pub use load_state::LoadState;
#[cfg(any(test, feature = "test-helpers"))]
pub use model::ModelLoadStates;
pub use model::{DerivedProjections, Model, ModelChanged, NoProjections};
pub use mutation_operations::MutationOperations;
pub use operations::KanbanOperations;
pub use prefix::{
    allocate_card_number, allocate_sprint_number, effective_card_prefix, effective_prefixes,
    normalize_prefix_rows, Prefix,
};
pub use prefix_backfill::{
    plan_prefix_backfill, BackfillBoard, BackfillRow, BackfillSprint, DEFAULT_CARD_PREFIX,
    DEFAULT_SPRINT_PREFIX,
};
pub use prefix_integrity::{
    ensure_namespace_unreferenced, ensure_prefix_rows_exist, unbacked_namespaces,
};
pub use prefix_resolution::{resolve as resolve_prefix, PrefixAxis};
pub use query::{
    card_matches_labels, count_filtered_cards, filter_and_sort_boards, filter_and_sort_cards,
    parse_csv_labels, resolve_board_sort,
    sprint::{
        calculate_points, calculate_points_by_ids, get_sprint_cards, get_sprint_completed_cards,
        get_sprint_uncompleted_cards, partition_sprint_cards, sort_card_ids,
    },
    ArchivedFilter, BoardListFilter, CardListFilter, CardQueryBuilder,
};
pub use resolved::Resolved;
pub use search::{
    find_boards_by_name, find_cards_by_identifier, find_columns_by_name,
    find_sprints_by_query_global, find_sprints_by_query_on_board, format_ambiguous_matches,
    parse_identifier, resolve_card_prefix_by_ids, BranchNameSearcher, CardSearcher,
    CompositeSearcher, FieldSearcher, ParsedIdentifier, SearchBy, Searcher, TitleSearcher,
};
pub use snapshot::Snapshot;
pub use sort::{
    get_sorter_for_field, resolve_sort, sort_boards_in_place, sort_cards_in_place, OrderedSorter,
    SortBy,
};
pub use sprint::{Sprint, SprintId, SprintStatus, SprintUpdate};
pub use sprint_factory::{NewSprint, SprintRecord};
pub use sprint_log::SprintLog;
pub use task_list_view::TaskListView;
pub use undo_operations::UndoOperations;
pub use wip::check_wip_limit;

pub use command_batch::CommandBatch;
pub use command_store::CommandStore;
pub use data_store::{DataStore, GraphMutFn};

pub use error::{
    AmbiguousMatch, BatchResolutionCause, BatchResolutionFailure, DependencyError, DomainError,
    KanbanError, KanbanResult,
};
