use roxmltree::Document;
#[cfg(target_arch = "x86")]
use scoped_error::Frame;
use scoped_error::{expect_error, impl_context_error};

#[derive(Debug)]
pub(crate) struct Release {
    pub(crate) version: String,
    pub(crate) channel: String,
    pub(crate) url: String,
}

const RELEASES: &str = "https://chewing.im/releases/im.chewing.windows_chewing_tsf.releases.xml";

pub(crate) fn fetch_releases() -> Result<Vec<Release>, FetchReleasesError> {
    #[cfg(target_arch = "x86")]
    return Err(FetchReleasesError::from((
        "ureq is not available on i686".into(),
        Frame::from("Failed to download release metadata"),
    )));

    #[cfg(not(target_arch = "x86"))]
    expect_error("Failed to download release metadata", || {
        let releases_xml = ureq::get(RELEASES).call()?.body_mut().read_to_string()?;
        let doc = Document::parse(&releases_xml)?;
        let mut ret = vec![];
        for rel in doc.root_element().children() {
            if rel.has_tag_name("release")
                && rel.has_attribute("version")
                && rel.has_attribute("type")
            {
                let url = rel
                    .children()
                    .filter(|n| n.has_tag_name("url"))
                    .flat_map(|n| n.text())
                    .next()
                    .unwrap_or("")
                    .trim();
                ret.push(Release {
                    version: rel.attribute("version").unwrap().to_string(),
                    channel: rel.attribute("type").unwrap().to_string(),
                    url: url.to_string(),
                })
            }
        }
        Ok(ret)
    })
}

impl_context_error!(FetchReleasesError);
