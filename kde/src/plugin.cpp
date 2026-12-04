#include <kfilemetadata/extractionresult.h>
#include <kfilemetadata/properties.h>
#include <qcontainerfwd.h>
#include <qobject.h>

#include "plugin.hpp"

Plugin::Plugin(QObject *parent) : KFileMetaData::ExtractorPlugin(parent) {}

QStringList Plugin::mimetypes() const { return {"text/plain"}; }

void Plugin::extract(KFileMetaData::ExtractionResult *result) {
  result->add(KFileMetaData::Property::OriginUrl, QStringLiteral("interweb"));
}
