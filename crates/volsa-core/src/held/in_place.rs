//! A held volume read one value at a time where each lies, so that what reads a few values
//! spread through it, as a line of sight does, brings back none of the slabs it crosses.

use super::HeldVolume;
use crate::grid::Grid;
use crate::space::{Affine, Patient, Voxel};

/// A held volume as a grid whose every value is read where it lies: from memory, or, where its
/// slab is put away, that one number from the store, the slab left where it is. The values are
/// the same to the bit as the volume's own; only what reading them costs differs.
#[derive(Debug, Clone, Copy)]
pub struct InPlace<'a>(&'a HeldVolume);

impl HeldVolume {
    /// This volume as a grid read where its values lie (see [`InPlace`]): for a line of sight
    /// through a volume that may have been put away, which must not fill memory again with
    /// every slab it crosses.
    pub fn in_place(&self) -> InPlace<'_> {
        InPlace(self)
    }
}

impl Grid for InPlace<'_> {
    fn dims(&self) -> [u32; 3] {
        self.0.dims()
    }

    fn voxel_to_patient(&self) -> Affine<Voxel, Patient> {
        self.0.voxel_to_patient()
    }

    fn patient_to_voxel(&self) -> Affine<Patient, Voxel> {
        self.0.patient_to_voxel()
    }

    fn value(&self, col: u32, row: u32, slice: u32) -> Option<f32> {
        self.0.value_in_place(col, row, slice)
    }
}
