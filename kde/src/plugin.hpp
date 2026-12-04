#pragma once

#include <QtCore/QObject>
#include <QtCore/qobjectdefs.h>
#include <kfilemetadata/extractorplugin.h>
#include <qcontainerfwd.h>
#include <qobject.h>
#include <qtmetamacros.h>

class Plugin : public KFileMetaData::ExtractorPlugin {
  Q_OBJECT
  Q_INTERFACES(KFileMetaData::ExtractorPlugin)
  Q_PLUGIN_METADATA(IID kfilemetadata_extractor_iid FILE "extractor.json")

public:
  Plugin(QObject *parent = nullptr);

  QStringList mimetypes() const final;
  void extract(KFileMetaData::ExtractionResult *result) final;
};
