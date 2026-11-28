// Noctura patch: remembers which pieces each torrent has, in `<folder>/<infohash>.bitv`,
// without the rest of session persistence. Without it every app start re-hashes each
// cached film before it can play: 13 GB on a USB disk took ~2 minutes. With it the
// fastresume check reads a few random pieces instead. Same file format as the JSON
// persistence store, so this can go once librqbit offers fastresume on its own.

use std::path::PathBuf;

use anyhow::{Context, bail};
use librqbit_core::Id20;

use crate::{
    api::TorrentIdOrHash,
    bitv::{BitV, DiskBackedBitV},
    bitv_factory::BitVFactory,
    spawn_utils::BlockingSpawner,
    type_aliases::BF,
};

pub struct FolderBitVFactory {
    folder: PathBuf,
    spawner: BlockingSpawner,
}

impl FolderBitVFactory {
    pub fn new(folder: PathBuf, spawner: BlockingSpawner) -> anyhow::Result<Self> {
        std::fs::create_dir_all(&folder)
            .with_context(|| format!("error creating bitfield folder {folder:?}"))?;
        Ok(Self { folder, spawner })
    }

    fn filename(&self, id: TorrentIdOrHash) -> anyhow::Result<PathBuf> {
        let hash: Id20 = match id {
            TorrentIdOrHash::Hash(hash) => hash,
            TorrentIdOrHash::Id(_) => bail!("bitfields are stored by info hash only"),
        };
        Ok(self.folder.join(format!("{hash:?}.bitv")))
    }
}

#[async_trait::async_trait]
impl BitVFactory for FolderBitVFactory {
    async fn load(&self, id: TorrentIdOrHash) -> anyhow::Result<Option<Box<dyn BitV>>> {
        let filename = self.filename(id)?;
        if !filename.exists() {
            return Ok(None);
        }
        let bitv = DiskBackedBitV::new(filename, self.spawner.clone()).await?;
        Ok(Some(bitv.into_dyn()))
    }

    async fn clear(&self, id: TorrentIdOrHash) -> anyhow::Result<()> {
        let filename = self.filename(id)?;
        match tokio::fs::remove_file(&filename).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(e).with_context(|| format!("error removing {filename:?}"))
            }
            _ => Ok(()),
        }
    }

    async fn store_initial_check(
        &self,
        id: TorrentIdOrHash,
        b: BF,
    ) -> anyhow::Result<Box<dyn BitV>> {
        let filename = self.filename(id)?;
        let tmp_filename = filename.with_extension("bitv.tmp");
        tokio::fs::write(&tmp_filename, b.as_raw_slice())
            .await
            .with_context(|| format!("error writing {tmp_filename:?}"))?;
        tokio::fs::rename(&tmp_filename, &filename)
            .await
            .with_context(|| format!("error renaming {tmp_filename:?}"))?;
        Ok(DiskBackedBitV::new(filename, self.spawner.clone())
            .await?
            .into_dyn())
    }
}
