//! Two indexes made one: an export added to the one open.

use std::collections::{BTreeMap, HashSet};

use volsa_core::{SeriesId, StudyInfo};

use super::found::in_the_list;
use super::{Index, IndexedSeries};
use crate::document;

impl Index {
    /// This index with `added`, the index of another export, joined to it: as one export
    /// holding the files of both would be indexed. A study in both holds the series of both;
    /// a series already listed here is not listed again, so an export added twice adds
    /// nothing. The studies, series and documents are in the order an index keeps them in.
    #[must_use]
    pub fn joined(&self, added: &Index) -> Index {
        let listed: HashSet<&SeriesId> = self.series.iter().map(|series| &series.info.id).collect();
        let new = added
            .series
            .iter()
            .filter(|series| !listed.contains(&series.info.id));
        let mut by_study: BTreeMap<&str, (StudyInfo, Vec<IndexedSeries>)> = BTreeMap::new();
        for study in self.studies.iter().chain(&added.studies) {
            by_study.entry(study.id.0.as_str()).or_insert_with(|| {
                (
                    StudyInfo {
                        series: Vec::new(),
                        ..study.clone()
                    },
                    Vec::new(),
                )
            });
        }
        for series in self.series.iter().chain(new) {
            let study = self
                .study_of(&series.info.id)
                .or_else(|| added.study_of(&series.info.id));
            if let Some((_, listed)) = study.and_then(|study| by_study.get_mut(study)) {
                listed.push(series.clone());
            }
        }
        let mut studies: Vec<_> = by_study.into_values().collect();
        studies.sort_by(|(a, _), (b, _)| {
            (a.date.is_none(), &a.date, &a.id).cmp(&(b.date.is_none(), &b.date, &b.id))
        });
        let mut index = Index {
            skipped: self.skipped.iter().chain(&added.skipped).cloned().collect(),
            refused: self.refused.iter().chain(&added.refused).cloned().collect(),
            ..Index::default()
        };
        index.skipped.sort();
        index.refused.sort_by(|a, b| a.entry.cmp(&b.entry));
        for (mut study, mut listed) in studies {
            listed.sort_by(|a, b| in_the_list(&a.info).cmp(&in_the_list(&b.info)));
            study.series = listed.iter().map(|series| series.info.clone()).collect();
            index.studies.push(study);
            index.series.append(&mut listed);
        }
        let documents = self
            .documents
            .iter()
            .chain(&added.documents)
            .cloned()
            .collect();
        index.documents = document::in_order(documents, &index.studies);
        index
    }

    /// The identifier of the study a series is listed in.
    fn study_of(&self, series: &SeriesId) -> Option<&str> {
        let study = self
            .studies
            .iter()
            .find(|study| study.series.iter().any(|info| info.id == *series))?;
        Some(study.id.0.as_str())
    }
}
