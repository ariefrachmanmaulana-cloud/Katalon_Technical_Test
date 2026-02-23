import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.util.KeywordUtil

/**
 * Langkah 1: Jalankan API Producer (POST)
 * Menugaskan Katalon untuk mengirim data ke server.
 */
def responseProducer = WS.sendRequest(findTestObject('Object Repository/PostData_Producer'))

// Validasi apakah Producer berhasil (Expected: 201 Created)
WS.verifyResponseStatusCode(responseProducer, 201)
KeywordUtil.logInfo("Producer Berhasil: Data telah dikirim ke server.")

/**
 * Langkah 2: Jalankan API Consumer (GET)
 * Menugaskan Katalon untuk menarik data dari server dan memvalidasinya.
 */
def responseConsumer = WS.sendRequest(findTestObject('Object Repository/GetData_Consumer'))

// Validasi apakah Consumer berhasil (Expected: 200 OK)
WS.verifyResponseStatusCode(responseConsumer, 200)
KeywordUtil.logInfo("Consumer Berhasil: Data berhasil ditarik dan diverifikasi.")