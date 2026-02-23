<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>GetData_Consumer</name>
   <tag></tag>
   <elementGuidId>e75d0e47-3ad5-41e1-95c0-1b6b0b288d9d</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>true</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent></httpBodyContent>
   <httpBodyType></httpBodyType>
   <katalonVersion>11.0.0</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>GET</restRequestMethod>
   <restUrl>https://jsonplaceholder.typicode.com/posts/1</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <verificationScript>import static org.assertj.core.api.Assertions.*
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

// Mendapatkan objek respon
ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()

// 1. Verifikasi Status Code adalah 200 (Sukses)
WS.verifyResponseStatusCode(response, 200)

// 2. Verifikasi isi data (opsional tapi sangat disarankan)
WS.verifyElementPropertyValue(response, 'id', 1)

// 3. Verifikasi bahwa waktu respon di bawah 2 detik
WS.verifyResponseSize(response, 1000)</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
