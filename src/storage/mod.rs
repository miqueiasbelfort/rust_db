pub const PAGE_SIZE: usize = 4096;
pub type PageId = u32;
pub type SlotId = u16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rid {
    pub page_id: PageId,
    pub slot_id: SlotId,
}